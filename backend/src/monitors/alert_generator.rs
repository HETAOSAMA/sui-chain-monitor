use super::types::*;
use chrono::Utc;
use serde_json;
use tracing;

pub struct AlertGenerator;

impl AlertGenerator {
    pub fn new() -> Self {
        Self
    }

    pub async fn generate_alerts(&self, analysis: &TransactionAnalysis, anomalies: &[Anomaly]) -> AlertData {
        let mut alerts = Vec::new();
        let mut alert_level = "info";

        for anomaly in anomalies {
            match anomaly.anomaly_type.as_str() {
                "high_gas_cost" => {
                    if let Some(transactions) = &anomaly.transactions {
                        let addresses: Vec<String> = transactions.iter()
                            .map(|tx| tx.sender.clone())
                            .collect();
                        
                        let address_count = addresses.len();
                        
                        alerts.push(Alert {
                            alert_type: "High Gas Cost Transactions".to_string(),
                            count: Some(address_count),
                            description: format!("Found {} transactions with unusually high gas costs", address_count),
                            addresses: Some(AlertAddresses::Simple(addresses)),
                        });
                        
                        if address_count > 10 {
                            alert_level = "warning";
                        }
                    }
                }
                "frequent_transactions" => {
                    if let Some(addresses) = &anomaly.addresses {
                        let address_counts: Vec<AddressCount> = addresses.iter()
                            .map(|sender| AddressCount {
                                address: sender.address.clone(),
                                count: sender.count,
                            })
                            .collect();
                        
                        alerts.push(Alert {
                            alert_type: "Frequent Transaction Activity".to_string(),
                            count: None,
                            description: "Detected addresses with high transaction frequency".to_string(),
                            addresses: Some(AlertAddresses::WithCounts(address_counts)),
                        });
                        
                        alert_level = "warning";
                    }
                }
                "high_object_changes" => {
                    if let Some(transactions) = &anomaly.transactions {
                        let addresses: Vec<String> = transactions.iter()
                            .map(|tx| tx.sender.clone())
                            .collect();
                        
                        let address_count = addresses.len();
                        
                        alerts.push(Alert {
                            alert_type: "Complex Transactions".to_string(),
                            count: Some(address_count),
                            description: format!("Found {} transactions with high object changes", address_count),
                            addresses: Some(AlertAddresses::Simple(addresses)),
                        });
                        
                        if address_count > 5 {
                            alert_level = "warning";
                        }
                    }
                }
                "failed_transactions" => {
                    if let Some(count) = anomaly.count {
                        alerts.push(Alert {
                            alert_type: "Failed Transactions".to_string(),
                            count: Some(count),
                            description: format!("Detected {} failed transactions", count),
                            addresses: None,
                        });
                        
                        if count > 10 {
                            alert_level = "critical";
                        }
                    }
                }
                _ => {
                    tracing::debug!("未知异常类型: {}", anomaly.anomaly_type);
                }
            }
        }

        // 如果没有异常，生成基本信息告警
        if alerts.is_empty() {
            alerts.push(Alert {
                alert_type: "Normal Activity".to_string(),
                count: Some(analysis.total_count),
                description: format!("Processed {} transactions successfully", analysis.total_count),
                addresses: None,
            });
        }

        AlertData {
            timestamp: Utc::now().to_rfc3339(),
            alert_level: alert_level.to_string(),
            alerts,
        }
    }

    pub async fn handle_alerts(&self, alert_data: &AlertData) {
        tracing::info!("🚨 告警处理开始");
        
        // 生成格式化的 JSON 输出
        match serde_json::to_string_pretty(alert_data) {
            Ok(json_output) => {
                tracing::info!("📋 告警详情 JSON:\n{}", json_output);
                
                // 根据告警级别决定处理方式
                match alert_data.alert_level.as_str() {
                    "critical" => {
                        tracing::error!("🔴 严重告警: 检测到关键问题");
                        // 这里可以添加发送紧急通知的逻辑
                    }
                    "warning" => {
                        tracing::warn!("🟡 警告告警: 检测到异常活动");
                        // 这里可以添加发送警告通知的逻辑
                    }
                    _ => {
                        tracing::info!("🟢 信息告警: 正常监控信息");
                    }
                }
            }
            Err(e) => {
                tracing::error!("生成告警 JSON 失败: {:?}", e);
            }
        }
        
        tracing::info!("✅ 告警处理完成");
    }
}