mod utils;
mod monitors; 

use axum::{
    http::{HeaderValue, Method},
    routing::get,
    Router,
};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utils::config::AppConfig;
use monitors::sui_monitor::SuiMonitor;

pub struct AppState {
    pub config: AppConfig,
    pub db: PgPool,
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

    // 初始化数据库连接postgreSQL
    let db = PgPool::connect(&config.database.url).await;
    let pool = match db {
        Ok(pool) => {
            tracing::info!("数据库连接成功");
            pool
        },
        Err(e) => {
            tracing::error!("数据库连接失败: {:?}", e);
            return Err(anyhow::anyhow!("数据库连接失败"));
        }
        
    };
    // 如果数据库不存在表则创建
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| {
            tracing::error!("数据库迁移失败: {:?}", e);
            anyhow::anyhow!("数据库迁移失败")
        })?;
    // 创建应用状态
    let state = Arc::new(AppState { config: config.clone(), db:pool });
        // 创建 Sui 监控器并启动监控任务
    let mut sui_monitor = SuiMonitor::new(
        Some("https://fullnode.mainnet.sui.io:443".to_string()),
        Some(5), // 每5秒轮询一次
        state.db.clone(),
    );

    // 启动 Sui 事件监控任务（独立线程）
    let sui_handle = tokio::spawn(async move {
        sui_monitor.start_with_retry().await;
    });
    
    // 配置CORS
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>()?)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(tower_http::cors::Any);
    
    // 构建路由
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        // .route("/health", get(handlers::health))
        // .route("/api/wallet/:address/balance", get(handlers::wallet::get_balance))
        // .route("/api/wallet/:address/transactions", get(handlers::wallet::get_transactions))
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
    }
    
    Ok(())
}