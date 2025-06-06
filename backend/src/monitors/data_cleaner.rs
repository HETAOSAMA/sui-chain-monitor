use super::types::*;
use sui_sdk::rpc_types::{SuiTransactionBlockResponse, SuiTransactionBlockDataAPI, SuiTransactionBlockEffectsAPI, ObjectChange};
use chrono::Utc;
use tracing;

pub struct DataCleaner;

impl DataCleaner {
    pub fn new() -> Self {
        Self
    }

    /// 基础数据清洗
    pub async fn clean_sui_transaction_data(&self, transactions: &[SuiTransactionBlockResponse]) -> Vec<CleanedTransaction> {
        let mut cleaned_transactions = Vec::new();
        
        for (index, tx) in transactions.iter().enumerate() {
            match self.process_single_transaction(tx, index).await {
                Ok(cleaned_tx) => cleaned_transactions.push(cleaned_tx),
                Err(e) => {
                    tracing::error!("处理交易 {} 失败: {:?}", tx.digest, e);
                    cleaned_transactions.push(self.create_error_transaction(tx, index, e));
                }
            }
        }
        
        tracing::info!("数据清洗完成: 成功处理 {}/{} 个交易", 
                      cleaned_transactions.iter().filter(|tx| tx.error.is_none()).count(),
                      transactions.len());
        
        cleaned_transactions
    }

    async fn process_single_transaction(&self, tx: &SuiTransactionBlockResponse, index: usize) -> anyhow::Result<CleanedTransaction> {
        let transaction_data = tx.transaction.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Missing transaction data"))?;

        // 使用 SuiTransactionBlockDataAPI trait 方法获取 gas 数据
        let gas_data = transaction_data.data.gas_data();

        let effects = tx.effects.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Missing transaction effects"))?;

        let gas_used = effects.gas_cost_summary();

        let gas_usage = GasUsage {
            computation_cost: gas_used.computation_cost,
            storage_cost: gas_used.storage_cost,
            storage_rebate: gas_used.storage_rebate,
        };

        let total_gas_cost = (gas_usage.computation_cost + gas_usage.storage_cost)
            .saturating_sub(gas_usage.storage_rebate) * gas_data.price;

        let object_changes_count = tx.object_changes.as_ref().map_or(0, |changes| changes.len());
        let events_count = tx.events.as_ref().map_or(0, |events| events.data.len());

        let status = effects.status().to_string();
        let is_success = effects.status().is_ok();

        let transaction_type = self.determine_transaction_type(tx).await;
        let transfers = self.extract_transfers(tx).await;

        Ok(CleanedTransaction {
            index,
            digest: tx.digest.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            sender: Some(transaction_data.data.sender().to_string()),
            gas_price: gas_data.price,
            gas_budget: gas_data.budget,
            gas_used: gas_usage,
            status,
            epoch: effects.executed_epoch(),
            object_changes_count,
            events_count,
            transaction_type,
            is_success,
            total_gas_cost,
            transfers,
            error: None,
        })
    }

    fn create_error_transaction(&self, tx: &SuiTransactionBlockResponse, index: usize, error: anyhow::Error) -> CleanedTransaction {
        CleanedTransaction {
            index,
            digest: tx.digest.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            sender: None,
            gas_price: 0,
            gas_budget: 0,
            gas_used: GasUsage {
                computation_cost: 0,
                storage_cost: 0,
                storage_rebate: 0,
            },
            status: "error".to_string(),
            epoch: 0,
            object_changes_count: 0,
            events_count: 0,
            transaction_type: "unknown".to_string(),
            is_success: false,
            total_gas_cost: 0,
            transfers: Vec::new(),
            error: Some(error.to_string()),
        }
    }

    async fn determine_transaction_type(&self, tx: &SuiTransactionBlockResponse) -> String {
        if let Some(transaction) = &tx.transaction {
            match &transaction.data {
                sui_sdk::rpc_types::SuiTransactionBlockData::V1(data) => {
                    // 使用 SuiTransactionBlockDataAPI trait 方法获取交易类型
                    match data.transaction() {
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ProgrammableTransaction(ptx) => {
                            if ptx.commands.is_empty() {
                                return "empty_programmable".to_string();
                            }
                            
                            // 检查第一个命令来判断主要类型
                            match &ptx.commands[0] {
                                sui_sdk::rpc_types::SuiCommand::TransferObjects(_, _) => "transfer".to_string(),
                                sui_sdk::rpc_types::SuiCommand::MoveCall(_) => "move_call".to_string(),
                                sui_sdk::rpc_types::SuiCommand::SplitCoins(_, _) => "split_coins".to_string(),
                                sui_sdk::rpc_types::SuiCommand::MergeCoins(_, _) => "merge_coins".to_string(),
                                sui_sdk::rpc_types::SuiCommand::Publish(_) => "publish".to_string(),
                                sui_sdk::rpc_types::SuiCommand::Upgrade(_, _, _) => "upgrade".to_string(),
                                sui_sdk::rpc_types::SuiCommand::MakeMoveVec(_, _) => "make_move_vec".to_string(),
                            }
                        }
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ChangeEpoch(_) => "change_epoch".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::Genesis(_) => "genesis".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ConsensusCommitPrologue(_) => "consensus_commit_prologue".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ConsensusCommitPrologueV2(_) => "consensus_commit_prologue_v2".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ConsensusCommitPrologueV3(_) => "consensus_commit_prologue_v3".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::ConsensusCommitPrologueV4(_) => "consensus_commit_prologue_v4".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::AuthenticatorStateUpdate(_) => "authenticator_state_update".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::RandomnessStateUpdate(_) => "randomness_state_update".to_string(),
                        sui_sdk::rpc_types::SuiTransactionBlockKind::EndOfEpochTransaction(_) => "end_of_epoch".to_string(),
                    }
                }
            }
        } else {
            "unknown".to_string()
        }
    }

    async fn extract_transfers(&self, tx: &SuiTransactionBlockResponse) -> Vec<TransferInfo> {
        let mut transfers = Vec::new();
        
        if let Some(object_changes) = &tx.object_changes {
            for change in object_changes {
                match change {
                    ObjectChange::Transferred { 
                        sender, recipient, object_type, object_id, version, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "transferred".to_string(),
                            object_id: Some(object_id.to_string()),
                            object_type: Some(object_type.to_string()),
                            sender: Some(sender.to_string()),
                            recipient: Some(recipient.to_string()),
                            version: Some((*version).into()),
                        });
                    }
                    ObjectChange::Created { 
                        sender, owner, object_type, object_id, version, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "created".to_string(),
                            object_id: Some(object_id.to_string()),
                            object_type: Some(object_type.to_string()),
                            sender: Some(sender.to_string()),
                            recipient: Some(owner.to_string()),
                            version: Some((*version).into()),
                        });
                    }
                    ObjectChange::Mutated { 
                        sender, owner, object_type, object_id, version, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "mutated".to_string(),
                            object_id: Some(object_id.to_string()),
                            object_type: Some(object_type.to_string()),
                            sender: Some(sender.to_string()),
                            recipient: Some(owner.to_string()),
                            version: Some((*version).into()),
                        });
                    }
                    ObjectChange::Deleted { 
                        sender, object_type, object_id, version, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "deleted".to_string(),
                            object_id: Some(object_id.to_string()),
                            object_type: Some(object_type.to_string()),
                            sender: Some(sender.to_string()),
                            recipient: None,
                            version: Some((*version).into()),
                        });
                    }
                    ObjectChange::Wrapped { 
                        sender, object_type, object_id, version, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "wrapped".to_string(),
                            object_id: Some(object_id.to_string()),
                            object_type: Some(object_type.to_string()),
                            sender: Some(sender.to_string()),
                            recipient: None,
                            version: Some((*version).into()),
                        });
                    }
                    ObjectChange::Published { 
                        package_id, version, digest, modules, .. 
                    } => {
                        transfers.push(TransferInfo {
                            transfer_type: "published".to_string(),
                            object_id: Some(package_id.to_string()),
                            object_type: Some("package".to_string()),
                            sender: None,
                            recipient: None,
                            version: Some((*version).into()),
                        });
                    }
                }
            }
        }
        
        transfers
    }
}