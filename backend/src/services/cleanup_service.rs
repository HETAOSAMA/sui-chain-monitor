use sea_orm::{DatabaseConnection, EntityTrait, ColumnTrait, QueryFilter, TransactionTrait, PaginatorTrait};
use tokio::time::{sleep, Duration as TokioDuration};
use chrono::{Utc, Duration as ChronoDuration};
use tracing;

use crate::entities::{sui_transactions, sui_transfers};

pub struct CleanupService {
    db: DatabaseConnection,
    retention_hours: i64,
    cleanup_interval: TokioDuration,
}

impl CleanupService {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            db,
            retention_hours: 48,
            cleanup_interval: TokioDuration::from_secs(6 * 3600), // 6小时
        }
    }

    pub fn with_config(
        db: DatabaseConnection, 
        retention_hours: i64, 
        cleanup_interval_hours: u64
    ) -> Self {
        Self {
            db,
            retention_hours,
            cleanup_interval: TokioDuration::from_secs(cleanup_interval_hours * 3600),
        }
    }

    pub async fn start(&self) {
        tracing::info!(
            "🧹 启动数据清理服务: 保留{}小时数据，每{}小时清理一次",
            self.retention_hours,
            self.cleanup_interval.as_secs() / 3600
        );

        // 立即执行一次清理
        self.perform_cleanup().await;

        loop {
            // 等待下次清理
            sleep(self.cleanup_interval).await;
            self.perform_cleanup().await;
        }
    }

    async fn perform_cleanup(&self) {
        let cutoff_time = Utc::now() - ChronoDuration::hours(self.retention_hours);
        
        tracing::info!(
            "🧹 开始清理{}小时前的数据，截止时间: {}",
            self.retention_hours,
            cutoff_time
        );

        match self.cleanup_old_data(cutoff_time).await {
            Ok((tx_count, transfer_count)) => {
                if tx_count > 0 || transfer_count > 0 {
                    tracing::info!(
                        "🧹 数据清理完成: 删除了 {} 条交易记录, {} 条转账记录",
                        tx_count, transfer_count
                    );
                } else {
                    tracing::debug!("🧹 数据清理完成: 没有需要删除的数据");
                }
            }
            Err(e) => {
                tracing::error!("❌ 数据清理失败: {:?}", e);
            }
        }
    }

    async fn cleanup_old_data(
        &self,
        cutoff_time: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<(u64, u64)> {
        let txn = self.db.begin().await?;

        // 先删除转账记录（避免外键约束）
        let deleted_transfers = sui_transfers::Entity::delete_many()
            .filter(sui_transfers::Column::CreatedAt.lt(cutoff_time))
            .exec(&txn)
            .await?;

        // 再删除交易记录
        let deleted_transactions = sui_transactions::Entity::delete_many()
            .filter(sui_transactions::Column::CreatedAt.lt(cutoff_time))
            .exec(&txn)
            .await?;

        txn.commit().await?;

        Ok((
            deleted_transactions.rows_affected,
            deleted_transfers.rows_affected,
        ))
    }

    pub async fn get_stats(&self) -> anyhow::Result<CleanupStats> {
        let transaction_count = sui_transactions::Entity::find().count(&self.db).await?;
        let transfer_count = sui_transfers::Entity::find().count(&self.db).await?;

        Ok(CleanupStats {
            transaction_count,
            transfer_count,
            retention_hours: self.retention_hours,
        })
    }
}

#[derive(Debug)]
pub struct CleanupStats {
    pub transaction_count: u64,
    pub transfer_count: u64,
    pub retention_hours: i64,
}