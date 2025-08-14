// Упрощенный Geyser plugin для Pump.fun событий

use agave_geyser_plugin_interface::geyser_plugin_interface::{
    GeyserPlugin, GeyserPluginError, ReplicaTransactionInfoVersions, Result as PluginResult,
    ReplicaAccountInfoVersions, ReplicaEntryInfoVersions, ReplicaBlockInfoVersions, SlotStatus,
};
use rusqlite::Connection;
use std::sync::Mutex;
use std::collections::HashMap;

mod modules;
use modules::{TransactionProcessor, DatabaseManager, Logger, InstructionInfo};

pub struct PumpFunPlugin {
    db_conn: Mutex<Connection>,
    logger: Logger,
    processor: TransactionProcessor,
    db_manager: DatabaseManager,
    slot_block_time: Mutex<HashMap<u64, i64>>,
}

impl PumpFunPlugin {
    fn get_signer(&self, info: &agave_geyser_plugin_interface::geyser_plugin_interface::ReplicaTransactionInfo) -> String {
        match &info.transaction.message {
            solana_message::VersionedMessage::Legacy(m) => {
                m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default()
            }
            solana_message::VersionedMessage::V0(m) => {
                m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default()
            }
        }
    }

    fn process_transaction(&self, info: &agave_geyser_plugin_interface::geyser_plugin_interface::ReplicaTransactionInfo, slot: u64) {
        let signature = info.signature.to_string();
        let block_time = self.slot_block_time.lock().ok().and_then(|m| m.get(&slot).cloned()).unwrap_or(0);
        let signer = self.get_signer(info);
        
        self.logger.log_transaction(&signature, slot, "processing");

        // Извлекаем инструкции Pump.fun
        let instructions = self.processor.extract_pumpfun_instructions(&info.transaction.message);
        
        if instructions.is_empty() {
            return;
        }

        let conn = match self.db_conn.lock() {
            Ok(c) => c,
            Err(_) => {
                self.logger.log_error("Failed to lock database connection");
                return;
            }
        };

        // Обрабатываем каждую инструкцию
        for (ix_data, mint_opt) in instructions {
            let mint = mint_opt.unwrap_or_default();
            if mint.is_empty() {
                continue;
            }

            if let Some(instruction_info) = self.processor.process_instruction(&ix_data, &mint) {
                match &instruction_info {
                    InstructionInfo::Create { name, symbol, .. } => {
                        if let Err(e) = self.db_manager.insert_mint(&conn, &instruction_info, slot as i64, 1, block_time, &signer, &signature) {
                            self.logger.log_error(&format!("Failed to insert mint: {}", e));
                        } else {
                            self.logger.log(&format!("MINT_CREATED {} {} {}", mint, symbol, name));
                        }
                    }
                    InstructionInfo::Buy { sol_amount, .. } => {
                        if let Err(e) = self.db_manager.insert_trade(&conn, &instruction_info, slot as i64, 1, block_time, &signer) {
                            self.logger.log_error(&format!("Failed to insert buy: {}", e));
                        } else {
                            self.logger.log_instruction(&signature, "buy", &mint, *sol_amount);
                            
                            // Проверяем градуацию
                            let virtual_balance = self.db_manager.calculate_virtual_sol_balance(&conn, &mint, *sol_amount);
                            if self.db_manager.check_graduation(&conn, &mint, virtual_balance, slot) {
                                self.logger.log_graduation(&mint, slot, virtual_balance);
                            }
                        }
                    }
                    InstructionInfo::Sell { sol_amount, .. } => {
                        if let Err(e) = self.db_manager.insert_trade(&conn, &instruction_info, slot as i64, 1, block_time, &signer) {
                            self.logger.log_error(&format!("Failed to insert sell: {}", e));
                        } else {
                            self.logger.log_instruction(&signature, "sell", &mint, *sol_amount);
                        }
                    }
                }
            }
        }
    }
}

impl GeyserPlugin for PumpFunPlugin {
    fn name(&self) -> &'static str {
        "PumpFunSimplePlugin"
    }

    fn on_load(&mut self, config_file: &str, _is_reload: bool) -> PluginResult<()> {
        self.logger.log(&format!("Loading plugin with config: {}", config_file));
        
        // Инициализация схемы БД
        if let Ok(conn) = self.db_conn.lock() {
            if let Err(e) = self.db_manager.initialize_schema(&conn) {
                self.logger.log_error(&format!("Failed to initialize database schema: {}", e));
                return Err(GeyserPluginError::ConfigFileReadError { msg: format!("Database error: {}", e) });
            }
        }

        self.logger.log("Plugin loaded successfully");
        Ok(())
    }

    fn on_unload(&mut self) {
        self.logger.log("Plugin unloading");
    }

    fn update_account(
        &self,
        _account: ReplicaAccountInfoVersions,
        _slot: u64,
        _is_startup: bool,
    ) -> PluginResult<()> {
        Ok(())
    }

    fn notify_end_of_startup(&self) -> PluginResult<()> {
        self.logger.log("End of startup notification");
        Ok(())
    }

    fn update_slot_status(
        &self,
        slot: u64,
        _parent: Option<u64>,
        status: SlotStatus,
    ) -> PluginResult<()> {
        // Не логируем slot status для уменьшения спама
        Ok(())
    }

    fn notify_transaction(
        &self,
        transaction: ReplicaTransactionInfoVersions,
        slot: u64,
    ) -> PluginResult<()> {
        match transaction {
            ReplicaTransactionInfoVersions::V0_0_1(info) => {
                if !info.is_vote {
                    self.logger.log(&format!("V1_TX {} slot={}", info.signature, slot));
                    self.process_transaction(info, slot);
                }
            }
            ReplicaTransactionInfoVersions::V0_0_2(info) => {
                if !info.is_vote {
                    self.logger.log(&format!("V2_TX {} slot={}", info.signature, slot));
                    self.process_transaction(info, slot);
                }
            }
            ReplicaTransactionInfoVersions::V0_0_3(info) => {
                if !info.is_vote {
                    self.logger.log(&format!("V3_TX {} slot={}", info.signature, slot));
                    self.process_transaction(info, slot);
                }
            }
        }
        Ok(())
    }

    fn notify_block_metadata(
        &self,
        blockinfo: ReplicaBlockInfoVersions,
    ) -> PluginResult<()> {
        // Сохраняем block_time для слотов
        match blockinfo {
            ReplicaBlockInfoVersions::V0_0_1(b) => {
                if let Some(bt) = b.block_time {
                    if let Ok(mut m) = self.slot_block_time.lock() {
                        m.insert(b.slot, bt);
                    }
                }
            }
            ReplicaBlockInfoVersions::V0_0_2(b) => {
                if let Some(bt) = b.block_time {
                    if let Ok(mut m) = self.slot_block_time.lock() {
                        m.insert(b.slot, bt);
                    }
                }
            }
            ReplicaBlockInfoVersions::V0_0_3(b) => {
                if let Some(bt) = b.block_time {
                    if let Ok(mut m) = self.slot_block_time.lock() {
                        m.insert(b.slot, bt);
                    }
                }
            }
            ReplicaBlockInfoVersions::V0_0_4(b) => {
                if let Some(bt) = b.block_time {
                    if let Ok(mut m) = self.slot_block_time.lock() {
                        m.insert(b.slot, bt);
                    }
                }
            }
        }
        Ok(())
    }

    fn notify_entry(&self, _entry: ReplicaEntryInfoVersions) -> PluginResult<()> {
        Ok(())
    }
}

#[no_mangle]
#[allow(improper_ctypes_definitions)]
pub unsafe extern "C" fn _create_plugin() -> *mut dyn GeyserPlugin {
    let db_path = "/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db";
    let log_path = "/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun-plugin-simple.log";
    
    let conn = match Connection::open(db_path) {
        Ok(c) => c,
        Err(_) => return std::ptr::null_mut(),
    };

    let logger = match Logger::new(log_path) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };

    let plugin = PumpFunPlugin {
        db_conn: Mutex::new(conn),
        logger,
        processor: TransactionProcessor::new(),
        db_manager: DatabaseManager::new(),
        slot_block_time: Mutex::new(HashMap::new()),
    };

    Box::into_raw(Box::new(plugin))
}
