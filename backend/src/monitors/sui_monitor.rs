use sui_sdk::SuiClientBuilder;
use sui_sdk::rpc_types::SuiTransactionBlockResponseOptions;
use tokio::time::{Duration, sleep};
use tracing;
use sea_orm::{DatabaseConnection, EntityTrait, Set, TransactionTrait};
use chrono::Utc;

use crate::monitors::CleanedTransaction;
use crate::entities::{sui_transactions, sui_transfers};

// 使用 super 来引用同级模块
use super::alert_generator::AlertGenerator;
use super::analyzer::TransactionAnalyzer;
use super::anomaly_detector::AnomalyDetector;
use super::data_cleaner::DataCleaner;

pub struct SuiMonitor {
    rpc_url: String,
    poll_interval: Duration,
    last_transaction_block: Option<u64>,
    data_cleaner: DataCleaner,
    analyzer: TransactionAnalyzer,
    anomaly_detector: AnomalyDetector,
    alert_generator: AlertGenerator,
    db_pool: DatabaseConnection,
}

impl SuiMonitor {
    pub fn new(rpc_url: Option<String>, poll_interval_secs: Option<u64>, db_pool: DatabaseConnection) -> Self {
        Self {
            rpc_url: rpc_url.unwrap_or_else(|| "https://fullnode.mainnet.sui.io:443".to_string()),
            poll_interval: Duration::from_secs(poll_interval_secs.unwrap_or(5)),
            last_transaction_block: None,
            data_cleaner: DataCleaner::new(),
            analyzer: TransactionAnalyzer::new(),
            anomaly_detector: AnomalyDetector::new(),
            alert_generator: AlertGenerator::new(),
            db_pool,
        }
    }

    pub async fn start_monitoring(&mut self) -> anyhow::Result<()> {
        tracing::info!("🚀 开始连接 Sui 网络...");

        let sui = SuiClientBuilder::default().build(&self.rpc_url).await?;

        tracing::info!("✅ Sui 连接成功，API 版本: {:?}", sui.api_version());
        tracing::info!("🌐 RPC URL: {}", self.rpc_url);

        // 获取初始交易块数量
        if self.last_transaction_block.is_none() {
            self.last_transaction_block =
                Some(sui.read_api().get_total_transaction_blocks().await?);
            tracing::info!("📊 初始交易块数量: {:?}", self.last_transaction_block);
        }

        tracing::info!("🔄 开始轮询 Sui 交易，间隔: {:?}", self.poll_interval);

        loop {
            match self.poll_transactions(&sui).await {
                Ok(_) => {}
                Err(e) => {
                    tracing::error!("❌ 轮询交易时出错: {:?}", e);
                }
            }

            sleep(self.poll_interval).await;
        }
    }

    /// 主要的交易监控方法
    async fn poll_transactions(&mut self, sui: &sui_sdk::SuiClient) -> anyhow::Result<()> {
        // 检查新的交易块
        let current_tx_blocks = sui.read_api().get_total_transaction_blocks().await?;

        if let Some(last_block) = self.last_transaction_block {
            if current_tx_blocks > last_block {
                tracing::info!("🆕 发现新的交易块: {} -> {}", last_block, current_tx_blocks);

                // 创建详细的交易响应选项
                let tx_options = SuiTransactionBlockResponseOptions {
                    show_input: true,
                    show_raw_input: false,
                    show_effects: true,
                    show_events: true,
                    show_object_changes: true,
                    show_balance_changes: true,
                    show_raw_effects: false,
                };

                // 直接使用 tx_options 查询交易
                let transactions = sui
                    .read_api()
                    .query_transaction_blocks(
                        sui_sdk::rpc_types::SuiTransactionBlockResponseQuery {
                            filter: None,
                            options: Some(tx_options),
                        },
                        None,
                        Some(50),
                        true,
                    )
                    .await?;

                if !transactions.data.is_empty() {
                    tracing::info!("📋 查询到 {} 个最近交易", transactions.data.len());

                    // 直接处理查询到的交易数据
                    self.process_transaction_pipeline(&transactions.data).await;
                }

                self.last_transaction_block = Some(current_tx_blocks);
            }
        }

        Ok(())
    }

    async fn process_transaction_pipeline(
        &self,
        transactions: &[sui_sdk::rpc_types::SuiTransactionBlockResponse],
    ) {
        tracing::info!("🔧 开始交易数据处理流水线...");

        // 1. 数据清洗
        let cleaned_transactions = self
            .data_cleaner
            .clean_sui_transaction_data(transactions)
            .await;
        // 2. 存储到数据库
        match self.store_transactions_to_db(&cleaned_transactions).await {
            Ok(_) => {
                tracing::info!(
                    "💾 成功存储 {} 条交易数据到数据库",
                    cleaned_transactions.len()
                );
            }
            Err(e) => {
                tracing::error!("💾 存储交易数据到数据库失败: {:?}", e);
            }
        }

        // // 2. 处理交易中包含的事件
        // self.process_transaction_events(transactions).await;

        // // 3. 数据分析
        // let analysis = self.analyzer.analyze_transactions(&cleaned_transactions).await;

        // // 4. 异常检测
        // let anomalies = self.anomaly_detector.detect_anomalies(&cleaned_transactions).await;
        // print!("🔍 检测到 {:?} ", anomalies);

        // 5. 生成告警
        // let alert_data = self.alert_generator.generate_alerts(&analysis, &anomalies).await;

        // 6. 处理告警
        // self.alert_generator.handle_alerts(&alert_data).await;

        tracing::info!("✅ 交易数据处理流水线完成");
    }

    async fn store_transactions_to_db(
        &self,
        cleaned_transactions: &[CleanedTransaction],
    ) -> anyhow::Result<()> {
        if cleaned_transactions.is_empty() {
            return Ok(());
        }

        // 使用 SeaORM 事务确保数据一致性
        let txn = self.db_pool.begin().await?;

        // 批量插入交易记录
        let mut tx_models = Vec::new();
        for tx in cleaned_transactions {
            let tx_model = sui_transactions::ActiveModel {
                index_num: Set(tx.index as i32),
                digest: Set(tx.digest.clone()),
                timestamp: Set(tx.timestamp.clone()), 
                sender: Set(tx.sender.clone()), 
                gas_price: Set(tx.gas_price as i64),
                gas_budget: Set(tx.gas_budget as i64),
                computation_cost: Set(tx.gas_used.computation_cost as i64),
                storage_cost: Set(tx.gas_used.storage_cost as i64),
                storage_rebate: Set(tx.gas_used.storage_rebate as i64),
                status: Set(tx.status.clone()),
                epoch: Set(tx.epoch as i64),
                object_changes_count: Set(tx.object_changes_count as i32),
                events_count: Set(tx.events_count as i32),
                transaction_type: Set(tx.transaction_type.clone()),
                is_success: Set(tx.is_success),
                total_gas_cost: Set(tx.total_gas_cost as i64),
                error_message: Set(tx.error.clone()),
                created_at: Set(Some(Utc::now().into())),
                ..Default::default()
            };
            tx_models.push(tx_model);
        }

        // 批量插入交易记录，忽略重复的digest
        if !tx_models.is_empty() {
            // 使用批量插入并处理冲突
            match sui_transactions::Entity::insert_many(tx_models).exec(&txn).await {
                Ok(_) => {
                    tracing::debug!("成功批量插入交易记录");
                },
                Err(e) => {
                    let error_str = e.to_string();
                    // 如果是唯一约束错误，尝试逐个插入以跳过重复的记录
                    if error_str.contains("duplicate key") || 
                       error_str.contains("unique constraint") || 
                       error_str.contains("UNIQUE constraint failed") {
                        tracing::warn!("检测到重复记录，切换到逐个插入模式");
                        
                        // 重新创建 tx_models（因为之前的已经被消费了）
                        let mut individual_tx_models = Vec::new();
                        for tx in cleaned_transactions {
                            let tx_model = sui_transactions::ActiveModel {
                                index_num: Set(tx.index as i32),
                                digest: Set(tx.digest.clone()),
                                timestamp: Set(tx.timestamp.clone()),
                                sender: Set(tx.sender.clone()),
                                gas_price: Set(tx.gas_price as i64),
                                gas_budget: Set(tx.gas_budget as i64),
                                computation_cost: Set(tx.gas_used.computation_cost as i64),
                                storage_cost: Set(tx.gas_used.storage_cost as i64),
                                storage_rebate: Set(tx.gas_used.storage_rebate as i64),
                                status: Set(tx.status.clone()),
                                epoch: Set(tx.epoch as i64),
                                object_changes_count: Set(tx.object_changes_count as i32),
                                events_count: Set(tx.events_count as i32),
                                transaction_type: Set(tx.transaction_type.clone()),
                                is_success: Set(tx.is_success),
                                total_gas_cost: Set(tx.total_gas_cost as i64),
                                error_message: Set(tx.error.clone()),
                                created_at: Set(Some(Utc::now().into())),
                                ..Default::default()
                            };
                            individual_tx_models.push(tx_model);
                        }
                        
                        // 逐个插入，忽略重复
                        for tx_model in individual_tx_models {
                            match sui_transactions::Entity::insert(tx_model).exec(&txn).await {
                                Ok(_) => {},
                                Err(e) => {
                                    let individual_error = e.to_string();
                                    if !individual_error.contains("duplicate key") && 
                                       !individual_error.contains("unique constraint") &&
                                       !individual_error.contains("UNIQUE constraint failed") {
                                        return Err(e.into());
                                    }
                                    // 忽略重复记录错误
                                }
                            }
                        }
                    } else {
                        // 其他错误直接返回
                        return Err(e.into());
                    }
                }
            }
        }

        // 批量插入转账记录
        let mut transfer_models = Vec::new();
        for tx in cleaned_transactions {
            for transfer in &tx.transfers {
                let transfer_model = sui_transfers::ActiveModel {
                    transaction_digest: Set(tx.digest.clone()),
                    transfer_type: Set(transfer.transfer_type.clone()),
                    object_id: Set(transfer.object_id.clone()), // 已经是 Option<String>
                    object_type: Set(transfer.object_type.clone()), // 已经是 Option<String>
                    sender: Set(transfer.sender.clone()), // 已经是 Option<String>
                    recipient: Set(transfer.recipient.clone()), // 已经是 Option<String>
                    version: Set(transfer.version.map(|v| v as i64)),
                    created_at: Set(Some(Utc::now().into())),
                    ..Default::default()
                };
                transfer_models.push(transfer_model);
            }
        }

        if !transfer_models.is_empty() {
            // 批量插入转账记录
            match sui_transfers::Entity::insert_many(transfer_models).exec(&txn).await {
                Ok(_) => {
                    tracing::debug!("成功批量插入转账记录");
                },
                Err(e) => {
                    let error_str = e.to_string();
                    // 如果是唯一约束错误，尝试逐个插入
                    if error_str.contains("duplicate key") || 
                       error_str.contains("unique constraint") || 
                       error_str.contains("UNIQUE constraint failed") {
                        tracing::warn!("转账记录检测到冲突，切换到逐个插入模式");
                        
                        // 重新创建 transfer_models
                        let mut individual_transfer_models = Vec::new();
                        for tx in cleaned_transactions {
                            for transfer in &tx.transfers {
                                let transfer_model = sui_transfers::ActiveModel {
                                    transaction_digest: Set(tx.digest.clone()),
                                    transfer_type: Set(transfer.transfer_type.clone()),
                                    object_id: Set(transfer.object_id.clone()),
                                    object_type: Set(transfer.object_type.clone()),
                                    sender: Set(transfer.sender.clone()),
                                    recipient: Set(transfer.recipient.clone()),
                                    version: Set(transfer.version.map(|v| v as i64)),
                                    created_at: Set(Some(Utc::now().into())),
                                    ..Default::default()
                                };
                                individual_transfer_models.push(transfer_model);
                            }
                        }
                        
                        // 逐个插入转账记录
                        for transfer_model in individual_transfer_models {
                            match sui_transfers::Entity::insert(transfer_model).exec(&txn).await {
                                Ok(_) => {},
                                Err(e) => {
                                    let individual_error = e.to_string();
                                    if !individual_error.contains("duplicate key") && 
                                       !individual_error.contains("unique constraint") &&
                                       !individual_error.contains("UNIQUE constraint failed") {
                                        return Err(e.into());
                                    }
                                    // 忽略重复记录错误
                                }
                            }
                        }
                    } else {
                        // 其他错误直接返回
                        return Err(e.into());
                    }
                }
            }
        }

        // 提交事务
        txn.commit().await?;

        tracing::info!(
            "批量插入完成：{} 条交易，{} 条转账记录",
            cleaned_transactions.len(),
            cleaned_transactions.iter().map(|tx| tx.transfers.len()).sum::<usize>()
        );

        Ok(())
    }

    pub async fn start_with_retry(&mut self) {
        loop {
            if let Err(e) = self.start_monitoring().await {
                tracing::error!("💥 Sui 监控任务出错: {:?}", e);
                tracing::info!("⏰ 5秒后重试...");
                sleep(Duration::from_secs(5)).await;
            }
        }
    }
}
