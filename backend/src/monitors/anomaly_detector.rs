use super::types::*;
use std::collections::HashMap;
use tracing;

pub struct AnomalyDetector;

impl AnomalyDetector {
    pub fn new() -> Self {
        Self
    }

    /// 异常检测
    pub async fn detect_anomalies(&self, transactions: &[CleanedTransaction]) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();

        // 检测高Gas费用交易
        if let Some(high_gas_anomaly) = self.detect_high_gas_transactions(transactions).await {
            anomalies.push(high_gas_anomaly);
        }

        // 检测频繁交易地址
        if let Some(frequent_tx_anomaly) = self.detect_frequent_transactions(transactions).await {
            anomalies.push(frequent_tx_anomaly);
        }

        // 检测高对象变更交易
        if let Some(high_changes_anomaly) = self.detect_high_object_changes(transactions).await {
            anomalies.push(high_changes_anomaly);
        }

        // 检测失败率异常
        if let Some(failure_anomaly) = self.detect_high_failure_rate(transactions).await {
            anomalies.push(failure_anomaly);
        }

        if !anomalies.is_empty() {
            tracing::warn!("检测到 {} 个异常情况", anomalies.len());
            for anomaly in &anomalies {
                tracing::warn!("异常类型: {}", anomaly.anomaly_type);
            }
        }

        anomalies
    }

    async fn detect_high_gas_transactions(&self, transactions: &[CleanedTransaction]) -> Option<Anomaly> {
        let high_gas_txs: Vec<_> = transactions.iter()
            .filter(|tx| tx.total_gas_cost > Thresholds::HIGH_GAS_COST)
            .collect();
        
        if high_gas_txs.is_empty() {
            return None;
        }

        Some(Anomaly {
            anomaly_type: "high_gas_cost".to_string(),
            count: Some(high_gas_txs.len()),
            transactions: Some(high_gas_txs.iter().map(|tx| AnomalyTransaction {
                digest: tx.digest.clone(),
                sender: tx.sender.clone().unwrap_or_default(),
                gas_cost: Some(tx.total_gas_cost),
                gas_price: Some(tx.gas_price),
                object_changes_count: None,
            }).collect()),
            addresses: None,
        })
    }

    async fn detect_frequent_transactions(&self, transactions: &[CleanedTransaction]) -> Option<Anomaly> {
        let mut sender_counts = HashMap::new();
        for tx in transactions {
            if let Some(sender) = &tx.sender {
                *sender_counts.entry(sender.clone()).or_insert(0) += 1;
            }
        }
        
        let frequent_senders: Vec<_> = sender_counts.into_iter()
            .filter(|(_, count)| *count > Thresholds::FREQUENT_TRANSACTION_COUNT)
            .map(|(address, count)| SenderCount { address, count })
            .collect();
        
        if frequent_senders.is_empty() {
            return None;
        }

        Some(Anomaly {
            anomaly_type: "frequent_transactions".to_string(),
            count: Some(frequent_senders.len()),
            transactions: None,
            addresses: Some(frequent_senders),
        })
    }

    async fn detect_high_object_changes(&self, transactions: &[CleanedTransaction]) -> Option<Anomaly> {
        let high_object_changes: Vec<_> = transactions.iter()
            .filter(|tx| tx.object_changes_count > Thresholds::HIGH_OBJECT_CHANGES)
            .collect();
        
        if high_object_changes.is_empty() {
            return None;
        }

        Some(Anomaly {
            anomaly_type: "high_object_changes".to_string(),
            count: Some(high_object_changes.len()),
            transactions: Some(high_object_changes.iter().map(|tx| AnomalyTransaction {
                digest: tx.digest.clone(),
                sender: tx.sender.clone().unwrap_or_default(),
                gas_cost: None,
                gas_price: None,
                object_changes_count: Some(tx.object_changes_count),
            }).collect()),
            addresses: None,
        })
    }

    async fn detect_high_failure_rate(&self, transactions: &[CleanedTransaction]) -> Option<Anomaly> {
        if transactions.len() < 10 {
            return None; // 样本太小，不检测
        }

        let failure_count = transactions.iter().filter(|tx| !tx.is_success).count();
        let failure_rate = (failure_count as f64 / transactions.len() as f64) * 100.0;

        if failure_rate > 20.0 { // 失败率超过20%
            let failed_txs: Vec<_> = transactions.iter()
                .filter(|tx| !tx.is_success)
                .collect();

            Some(Anomaly {
                anomaly_type: "high_failure_rate".to_string(),
                count: Some(failure_count),
                transactions: Some(failed_txs.iter().map(|tx| AnomalyTransaction {
                    digest: tx.digest.clone(),
                    sender: tx.sender.clone().unwrap_or_default(),
                    gas_cost: Some(tx.total_gas_cost),
                    gas_price: Some(tx.gas_price),
                    object_changes_count: Some(tx.object_changes_count),
                }).collect()),
                addresses: None,
            })
        } else {
            None
        }
    }
}