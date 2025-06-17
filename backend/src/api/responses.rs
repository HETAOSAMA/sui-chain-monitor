use serde::{Deserialize, Serialize};
use crate::monitors::types::{TransactionAnalysis, Anomaly, AlertData};

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: "Success".to_string(),
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            message,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AnalysisResponse {
    pub analysis: TransactionAnalysis,
    pub anomalies: Vec<Anomaly>,
    pub alerts: AlertData,
}

#[derive(Debug, Deserialize)]
pub struct AnalysisRequest {
    pub limit: Option<u64>,
    pub hours: Option<u32>, // 分析最近几小时的数据
    pub sort_by: Option<String>, // 排序类型: "time", "gas", "amount", "anomaly"
}