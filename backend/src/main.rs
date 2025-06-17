mod utils;
mod monitors;
mod entities; 
mod services;
mod api;
use services::CleanupService;

use axum::{
    http::{HeaderValue, Method},
    routing::get,
    Router,
};
use std::{sync::Arc, time::Duration};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utils::config::AppConfig;
use monitors::sui_monitor::SuiMonitor;
use sea_orm::Database;
use sea_orm::DatabaseConnection;
use sea_orm::ConnectOptions;
pub struct AppState {
    pub config: AppConfig,
    pub db: DatabaseConnection,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    /*
    加载配置 - 这里会读取 .env 文件
    */
    let config = AppConfig::new()?;
    tracing::info!("配置加载成功");

    // 初始化日志,使用config中的log_level
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(config.server.log_level.clone()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    /*
    加载配置 - 这里会读取 .env 文件
    */
    let config = AppConfig::new()?;
    tracing::info!("配置加载成功");
    
    // 打印一些配置信息用于验证
    tracing::info!("服务器将启动在: {}:{}", config.server.host, config.server.port);
    tracing::info!("数据库URL: {}", config.database.url);

    // 根据配置设置日志级别
    let sqlx_log_level = match config.server.log_level.as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        "info" => log::LevelFilter::Info,
        "warn" => log::LevelFilter::Warn,
        "error" => log::LevelFilter::Error,
        _ => log::LevelFilter::Info, // 默认
    };

    // 初始化数据库连接postgreSQL
    let mut opt = ConnectOptions::new(&config.database.url);
    opt.max_connections(20)           // 减少最大连接数
        .min_connections(2)           // 减少最小连接数
        .connect_timeout(Duration::from_secs(30))     // 增加连接超时
        .acquire_timeout(Duration::from_secs(30))     // 增加获取连接超时
        .idle_timeout(Duration::from_secs(300))       // 5分钟空闲超时
        .max_lifetime(Duration::from_secs(3600))      // 1小时最大生命周期
        .sqlx_logging(false)
        .sqlx_logging_level(sqlx_log_level)  // 使用动态设置的日志级别
        .set_schema_search_path(&config.database.schema);

    let db = Database::connect(opt).await?;

    // 创建应用状态
    let state = Arc::new(AppState { config: config.clone(), db:db });
        // 创建 Sui 监控器并启动监控任务
    let mut sui_monitor = SuiMonitor::new(
        Some("https://fullnode.mainnet.sui.io:443".to_string()),
        Some(2), // 每2秒轮询一次
        state.db.clone(),
    );

    // 启动 Sui 事件监控任务（独立线程）
    let sui_handle = tokio::spawn(async move {
        sui_monitor.start_with_retry().await;
    });

    // 创建清理服务
    let cleanup_service = CleanupService::new(state.db.clone());

    // 启动清理服务
    let cleanup_handle = tokio::spawn(async move {
        cleanup_service.start().await;
    });
    
    // 配置CORS
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>()?)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(tower_http::cors::Any);
    
    // 构建路由
    let app = Router::new()
        .route("/health", get(api::sui_analyze::health))
        .route("/api/analysis", get(api::sui_analyze::get_analysis))
        .route("/test", get(|| async { "test route works" }))
        .layer(cors)
        .with_state(state);
    
    // 启动服务器
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("🚀 服务器启动在 http://{}", addr);
    
    // 同时运行 HTTP 服务器和 Sui 监控任务
    tokio::select! {
        result = axum::serve(listener, app) => {
            if let Err(e) = result {
                tracing::error!("HTTP 服务器错误: {:?}", e);
            }
        }
        _ = sui_handle => {
            tracing::info!("Sui 监控任务结束");
        }
        _ = cleanup_handle => {
            tracing::info!("数据清理任务结束");
        }
    }
    
    Ok(())
}