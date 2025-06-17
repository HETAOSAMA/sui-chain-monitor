//! Sui链监控API模块
//! 
//! 支持的排序选项：
//! - "time": 按时间降序排序（默认）
//! - "gas": 按Gas费用降序排序
//! - "amount": 按交易金额降序排序（使用存储成本作为代理指标）
//! - "anomaly": 按异常程度排序（失败交易优先，然后按Gas费用排序）

use axum::{
    extract::{Query, State},
    http::{self, StatusCode},
    response::Json,
};
use sea_orm::{EntityTrait, QueryOrder, QuerySelect};
use std::sync::Arc;
use chrono::{DateTime, Utc, Duration as ChronoDuration};

use crate::{
    api::responses::{ApiResponse, AnalysisResponse, AnalysisRequest},
    entities::prelude::*,
    monitors::{
        analyzer::TransactionAnalyzer,
        anomaly_detector::AnomalyDetector,
        alert_generator::AlertGenerator,
        types::CleanedTransaction,
    },
    AppState,
};

/// 健康检查
pub async fn health() -> Json<ApiResponse<String>> {
    Json(ApiResponse::success("Sui Chain Monitor is running".to_string()))
}


/// 获取交易分析、异常检测和告警
pub async fn get_analysis(
    Query(params): Query<AnalysisRequest>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<AnalysisResponse>>, StatusCode> {
    let limit = params.limit.unwrap_or(10); // 只取前10条数据
    let hours = 24; // 固定为24小时内
    let sort_by = params.sort_by.as_deref().unwrap_or("time"); // 默认按时间排序

    // 计算时间范围
    let since = Utc::now() - ChronoDuration::hours(hours as i64);
    tracing::info!("🔍 开始分析请求: limit={}, hours={}, sort_by={}", limit, hours, sort_by);
    // 从数据库获取交易数据
    let transactions = match fetch_transactions_from_db(&state.db, limit, since, sort_by).await {
        Ok(txs) => txs,
        Err(e) => {
            tracing::error!("获取交易数据失败: {:?}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    
    tracing::info!("✅ 获取到 {} 条交易数据", transactions.len());

    if transactions.is_empty() {
        return Ok(Json(ApiResponse::success(AnalysisResponse {
            analysis: create_empty_analysis(),
            anomalies: vec![],
            alerts: create_empty_alerts(),
        })));
    }

    // 创建分析器
    let analyzer = TransactionAnalyzer::new();
    let anomaly_detector = AnomalyDetector::new();
    let alert_generator = AlertGenerator::new();

    // 执行分析
    let analysis = analyzer.analyze_transactions(&transactions).await;
    let anomalies = anomaly_detector.detect_anomalies(&transactions).await;
    let alerts = alert_generator.generate_alerts(&analysis, &anomalies).await;

    tracing::info!(
        "🔍 完成分析: {} 条交易, {} 个异常, {} 个告警",
        transactions.len(),
        anomalies.len(),
        alerts.alerts.len()
    );

    let response = AnalysisResponse {
        analysis,
        anomalies,
        alerts,
    };

    Ok(Json(ApiResponse::success(response)))
}

/// 仅获取异常检测结果
pub async fn get_anomalies(
    Query(params): Query<AnalysisRequest>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<Vec<crate::monitors::types::Anomaly>>>, StatusCode> {
    let limit = params.limit.unwrap_or(10); // 只取前10条数据
    let hours = 24; // 固定为24小时内
    let sort_by = params.sort_by.as_deref().unwrap_or("anomaly"); // 异常检测默认按异常程度排序

    let since = Utc::now() - ChronoDuration::hours(hours as i64);
    
    let transactions = match fetch_transactions_from_db(&state.db, limit, since, sort_by).await {
        Ok(txs) => txs,
        Err(e) => {
            tracing::error!("获取交易数据失败: {:?}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let anomaly_detector = AnomalyDetector::new();
    let anomalies = anomaly_detector.detect_anomalies(&transactions).await;

    Ok(Json(ApiResponse::success(anomalies)))
}

/// 仅获取告警信息
pub async fn get_alerts(
    Query(params): Query<AnalysisRequest>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<crate::monitors::types::AlertData>>, StatusCode> {
    let limit = params.limit.unwrap_or(10); // 只取前10条数据
    let hours = 24; // 固定为24小时内
    let sort_by = params.sort_by.as_deref().unwrap_or("gas"); // 告警默认按gas费用排序

    let since = Utc::now() - ChronoDuration::hours(hours as i64);
    
    let transactions = match fetch_transactions_from_db(&state.db, limit, since, sort_by).await {
        Ok(txs) => txs,
        Err(e) => {
            tracing::error!("获取交易数据失败: {:?}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    let analyzer = TransactionAnalyzer::new();
    let anomaly_detector = AnomalyDetector::new();
    let alert_generator = AlertGenerator::new();

    let analysis = analyzer.analyze_transactions(&transactions).await;
    let anomalies = anomaly_detector.detect_anomalies(&transactions).await;
    let alerts = alert_generator.generate_alerts(&analysis, &anomalies).await;

    Ok(Json(ApiResponse::success(alerts)))
}

/// 从数据库获取交易数据并转换为 CleanedTransaction
async fn fetch_transactions_from_db(
    db: &sea_orm::DatabaseConnection,
    limit: u64,
    since: DateTime<Utc>,
    sort_by: &str,
) -> anyhow::Result<Vec<CleanedTransaction>> {
    use sea_orm::{ColumnTrait, QueryFilter};
    use std::collections::HashMap;
    
    tracing::debug!("🔍 开始优化的连表查询，limit={}, since={}, sort_by={}", limit, since, sort_by);
    
    // 1. 先查询交易记录
    let mut query = SuiTransactions::find()
        .filter(crate::entities::sui_transactions::Column::CreatedAt.gte(since));
    
    // 根据排序类型添加排序条件
    let db_transactions = match sort_by {
        "gas" => {
            // 按gas费用降序排序
            query = query.order_by_desc(crate::entities::sui_transactions::Column::TotalGasCost);
            query.limit(limit).all(db).await?
        },
        "amount" => {
            // 按存储成本降序排序（作为交易金额的代理指标）
            query = query.order_by_desc(crate::entities::sui_transactions::Column::StorageCost);
            query.limit(limit).all(db).await?
        },
        "anomaly" => {
            // 按异常程度排序：失败的交易 + 高gas费用
            query = query
                .order_by_desc(crate::entities::sui_transactions::Column::IsSuccess)
                .order_by_desc(crate::entities::sui_transactions::Column::TotalGasCost);
            query.limit(limit).all(db).await?
        },
        _ => {
            // 默认按时间降序排序
            query = query.order_by_desc(crate::entities::sui_transactions::Column::CreatedAt);
            query.limit(limit).all(db).await?
        }
    };

    tracing::debug!("✅ 获取到 {} 条交易记录", db_transactions.len());

    if db_transactions.is_empty() {
        return Ok(vec![]);
    }

    // 2. 批量查询所有相关的转账记录
    let transaction_digests: Vec<String> = db_transactions
        .iter()
        .map(|tx| tx.digest.clone())
        .collect();

    tracing::debug!("🔄 批量查询转账记录，涉及 {} 个交易摘要", transaction_digests.len());

    let all_transfers = SuiTransfers::find()
        .filter(crate::entities::sui_transfers::Column::TransactionDigest.is_in(transaction_digests))
        .all(db)
        .await?;

    tracing::debug!("✅ 获取到 {} 条转账记录", all_transfers.len());

    // 3. 按交易摘要分组转账记录
    let mut transfers_by_digest: HashMap<String, Vec<_>> = HashMap::new();
    for transfer in all_transfers {
        transfers_by_digest
            .entry(transfer.transaction_digest.clone())
            .or_insert_with(Vec::new)
            .push(transfer);
    }

    // 4. 组装 CleanedTransaction
    let mut cleaned_transactions = Vec::new();
    
    for db_tx in db_transactions {
        // 获取该交易对应的转账记录
        let transfers = transfers_by_digest
            .get(&db_tx.digest)
            .cloned()
            .unwrap_or_default();

        // 转换转账记录
        let transfer_infos: Vec<crate::monitors::types::TransferInfo> = transfers
            .into_iter()
            .map(|transfer| crate::monitors::types::TransferInfo {
                transfer_type: transfer.transfer_type,
                object_id: transfer.object_id,
                object_type: transfer.object_type,
                sender: transfer.sender,
                recipient: transfer.recipient,
                version: transfer.version.map(|v| v as u64),
            })
            .collect();

        // 转换为 CleanedTransaction
        let cleaned_tx = CleanedTransaction {
            index: db_tx.index_num as usize,
            digest: db_tx.digest,
            timestamp: db_tx.timestamp,
            sender: db_tx.sender,
            gas_price: db_tx.gas_price as u64,
            gas_budget: db_tx.gas_budget as u64,
            gas_used: crate::monitors::types::GasUsage {
                computation_cost: db_tx.computation_cost as u64,
                storage_cost: db_tx.storage_cost as u64,
                storage_rebate: db_tx.storage_rebate as u64,
            },
            status: db_tx.status,
            epoch: db_tx.epoch as u64,
            object_changes_count: db_tx.object_changes_count as usize,
            events_count: db_tx.events_count as usize,
            transaction_type: db_tx.transaction_type,
            is_success: db_tx.is_success,
            total_gas_cost: db_tx.total_gas_cost as u64,
            transfers: transfer_infos,
            error: db_tx.error_message,
        };

        cleaned_transactions.push(cleaned_tx);
    }

    tracing::debug!("🎉 数据组装完成，返回 {} 条完整交易数据", cleaned_transactions.len());
    Ok(cleaned_transactions)
}

fn create_empty_analysis() -> crate::monitors::types::TransactionAnalysis {
    use std::collections::HashMap;
    
    crate::monitors::types::TransactionAnalysis {
        total_count: 0,
        success_rate: 0.0,
        gas_analysis: crate::monitors::types::GasAnalysis {
            avg_gas_price: 0,
            avg_gas_used: 0,
            total_gas_fees: 0,
            high_gas_transactions: 0,
        },
        transaction_types: HashMap::new(),
        unique_senders: 0,
        top_senders: vec![],
        time_range: crate::monitors::types::TimeRange {
            start: None,
            end: None,
        },
    }
}

fn create_empty_alerts() -> crate::monitors::types::AlertData {
    crate::monitors::types::AlertData {
        alerts: vec![],
        timestamp: chrono::Utc::now().to_rfc3339(),
        alert_level: "info".to_string(),
    }
}