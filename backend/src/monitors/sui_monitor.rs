use sqlx::PgPool;
use sui_sdk::SuiClientBuilder;
use sui_sdk::rpc_types::{EventFilter, SuiTransactionBlockResponseOptions};
use tokio::time::{Duration, sleep};
use tracing;

use crate::monitors::CleanedTransaction;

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
    db_pool: PgPool,
}

impl SuiMonitor {
    pub fn new(rpc_url: Option<String>, poll_interval_secs: Option<u64>, db_pool: PgPool) -> Self {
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

        // 使用事务确保数据一致性
        let mut tx_db = self.db_pool.begin().await?;

        // 批量插入交易记录
        let mut query_builder = sqlx::QueryBuilder::new(
            r#"INSERT INTO sui_transactions 
        (index_num, digest, timestamp, sender, gas_price, gas_budget, 
         computation_cost, storage_cost, storage_rebate, status, epoch,
         object_changes_count, events_count, transaction_type, is_success, 
         total_gas_cost, error_message) "#,
        );

        query_builder.push_values(cleaned_transactions, |mut b, tx| {
            b.push_bind(tx.index as i32)
                .push_bind(&tx.digest)
                .push_bind(&tx.timestamp)
                .push_bind(&tx.sender)
                .push_bind(tx.gas_price as i64)
                .push_bind(tx.gas_budget as i64)
                .push_bind(tx.gas_used.computation_cost as i64)
                .push_bind(tx.gas_used.storage_cost as i64)
                .push_bind(tx.gas_used.storage_rebate as i64)
                .push_bind(&tx.status)
                .push_bind(tx.epoch as i64)
                .push_bind(tx.object_changes_count as i32)
                .push_bind(tx.events_count as i32)
                .push_bind(&tx.transaction_type)
                .push_bind(tx.is_success)
                .push_bind(tx.total_gas_cost as i64)
                .push_bind(&tx.error);
        });

        query_builder.push(" ON CONFLICT (digest) DO NOTHING");

        let query = query_builder.build();
        query.execute(&mut *tx_db).await?;

        // 收集所有转账记录
        let mut all_transfers = Vec::new();
        for tx in cleaned_transactions {
            for transfer in &tx.transfers {
                all_transfers.push((
                    &tx.digest,
                    &transfer.transfer_type,
                    &transfer.object_id,
                    &transfer.object_type,
                    &transfer.sender,
                    &transfer.recipient,
                    transfer.version.map(|v| v as i64),
                ));
            }
        }

        // 批量插入转账记录
        if !all_transfers.is_empty() {
            let mut transfer_query_builder = sqlx::QueryBuilder::new(
                r#"INSERT INTO sui_transfers 
            (transaction_digest, transfer_type, object_id, object_type, sender, recipient, version) "#,
            );

            transfer_query_builder.push_values(&all_transfers, |mut b, transfer| {
                b.push_bind(transfer.0)
                    .push_bind(transfer.1)
                    .push_bind(transfer.2)
                    .push_bind(transfer.3)
                    .push_bind(transfer.4)
                    .push_bind(transfer.5)
                    .push_bind(transfer.6);
            });

            let transfer_query = transfer_query_builder.build();
            transfer_query.execute(&mut *tx_db).await?;
        }

        // 提交事务
        tx_db.commit().await?;

        tracing::info!(
            "批量插入完成：{} 条交易，{} 条转账记录",
            cleaned_transactions.len(),
            all_transfers.len()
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
