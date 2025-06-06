use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap};

#[derive(Debug, Clone)]
pub struct ProcessedSuiEvent {
    pub event_id: String,
    pub package_id: String,
    pub transaction_module: String,
    pub sender: String,
    pub event_type: String,
    pub timestamp_ms: Option<u64>,
    pub parsed_json: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanedTransaction {
    pub index: usize,
    pub digest: String,
    pub timestamp: String,
    pub sender: Option<String>,
    pub gas_price: u64,
    pub gas_budget: u64,
    pub gas_used: GasUsage,
    pub status: String,
    pub epoch: u64,
    pub object_changes_count: usize,
    pub events_count: usize,
    pub transaction_type: String,
    pub is_success: bool,
    pub total_gas_cost: u64,
    pub transfers: Vec<TransferInfo>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GasUsage {
    pub computation_cost: u64,
    pub storage_cost: u64,
    pub storage_rebate: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferInfo {
    pub transfer_type: String,
    pub object_id: Option<String>,
    pub object_type: Option<String>,
    pub sender: Option<String>,
    pub recipient: Option<String>,
    pub version: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionAnalysis {
    pub total_count: usize,
    pub success_rate: f64,
    pub gas_analysis: GasAnalysis,
    pub transaction_types: HashMap<String, usize>,
    pub unique_senders: usize,
    pub top_senders: Vec<(String, usize)>,
    pub time_range: TimeRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GasAnalysis {
    pub avg_gas_price: u64,
    pub avg_gas_used: u64,
    pub total_gas_fees: u64,
    pub high_gas_transactions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: Option<String>,
    pub end: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub anomaly_type: String,
    pub count: Option<usize>,
    pub transactions: Option<Vec<AnomalyTransaction>>,
    pub addresses: Option<Vec<SenderCount>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyTransaction {
    pub digest: String,
    pub sender: String,
    pub gas_cost: Option<u64>,
    pub gas_price: Option<u64>,
    pub object_changes_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SenderCount {
    pub address: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertData {
    pub timestamp: String,
    pub alert_level: String,
    pub alerts: Vec<Alert>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    #[serde(rename = "type")]
    pub alert_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<AlertAddresses>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AlertAddresses {
    Simple(Vec<String>),
    WithCounts(Vec<AddressCount>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressCount {
    pub address: String,
    pub count: usize,
}

// 常量定义
pub struct Thresholds;

impl Thresholds {
    pub const HIGH_GAS_COST: u64 = 1_000_000_000; // 1 SUI
    pub const HIGH_OBJECT_CHANGES: usize = 10;
    pub const FREQUENT_TRANSACTION_COUNT: usize = 3;
    pub const HIGH_GAS_WARNING: u64 = 500_000_000; // 0.5 SUI
}