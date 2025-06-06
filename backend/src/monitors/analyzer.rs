use super::types::*;
use std::collections::HashMap;
use tracing;

pub struct TransactionAnalyzer;

impl TransactionAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// 数据统计分析
    pub async fn analyze_transactions(&self, transactions: &[CleanedTransaction]) -> TransactionAnalysis {
        let total_count = transactions.len();
        
        if total_count == 0 {
            return self.create_empty_analysis();
        }

        let success_count = transactions.iter().filter(|tx| tx.is_success).count();
        let success_rate = (success_count as f64 / total_count as f64) * 100.0;

        let gas_analysis = self.analyze_gas_usage(transactions);
        let transaction_types = self.count_transaction_types(transactions);
        let (unique_senders, top_senders) = self.analyze_senders(transactions);
        let time_range = self.get_time_range(transactions);

        let analysis = TransactionAnalysis {
            total_count,
            success_rate,
            gas_analysis,
            transaction_types,
            unique_senders,
            top_senders,
            time_range,
        };

        tracing::info!("交易分析完成: 总数={}, 成功率={:.2}%, 唯一发送者={}", 
                      analysis.total_count, analysis.success_rate, analysis.unique_senders);

        analysis
    }

    fn create_empty_analysis(&self) -> TransactionAnalysis {
        TransactionAnalysis {
            total_count: 0,
            success_rate: 0.0,
            gas_analysis: GasAnalysis {
                avg_gas_price: 0,
                avg_gas_used: 0,
                total_gas_fees: 0,
                high_gas_transactions: 0,
            },
            transaction_types: HashMap::new(),
            unique_senders: 0,
            top_senders: Vec::new(),
            time_range: TimeRange {
                start: None,
                end: None,
            },
        }
    }

    fn analyze_gas_usage(&self, transactions: &[CleanedTransaction]) -> GasAnalysis {
        let total_count = transactions.len() as u64;
        
        let total_gas_fees: u64 = transactions.iter().map(|tx| tx.total_gas_cost).sum();
        let avg_gas_price = if total_count > 0 {
            transactions.iter().map(|tx| tx.gas_price).sum::<u64>() / total_count
        } else {
            0
        };
        let avg_gas_used = if total_count > 0 {
            transactions.iter().map(|tx| tx.gas_used.computation_cost).sum::<u64>() / total_count
        } else {
            0
        };
        let high_gas_transactions = transactions.iter()
            .filter(|tx| tx.total_gas_cost > Thresholds::HIGH_GAS_WARNING)
            .count();

        GasAnalysis {
            avg_gas_price,
            avg_gas_used,
            total_gas_fees,
            high_gas_transactions,
        }
    }

    fn count_transaction_types(&self, transactions: &[CleanedTransaction]) -> HashMap<String, usize> {
        let mut transaction_types = HashMap::new();
        for tx in transactions {
            *transaction_types.entry(tx.transaction_type.clone()).or_insert(0) += 1;
        }
        transaction_types
    }

    fn analyze_senders(&self, transactions: &[CleanedTransaction]) -> (usize, Vec<(String, usize)>) {
        let mut sender_counts = HashMap::new();
        for tx in transactions {
            if let Some(sender) = &tx.sender {
                *sender_counts.entry(sender.clone()).or_insert(0) += 1;
            }
        }
        
        let unique_senders = sender_counts.len();
        let mut top_senders: Vec<_> = sender_counts.into_iter().collect();
        top_senders.sort_by(|a, b| b.1.cmp(&a.1));
        top_senders.truncate(10);

        (unique_senders, top_senders)
    }

    fn get_time_range(&self, transactions: &[CleanedTransaction]) -> TimeRange {
        TimeRange {
            start: transactions.first().map(|tx| tx.timestamp.clone()),
            end: transactions.last().map(|tx| tx.timestamp.clone()),
        }
    }
}