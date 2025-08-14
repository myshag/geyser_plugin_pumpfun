use agave_geyser_plugin_interface::geyser_plugin_interface::{
    GeyserPlugin, GeyserPluginError, ReplicaAccountInfoVersions, ReplicaBlockInfoVersions,
    ReplicaTransactionInfoVersions, Result as PluginResult, SlotStatus,
};
use serde::{Deserialize, Serialize};
use serde_json;

use std::sync::{Arc, Mutex};

use std::fs::OpenOptions;
use std::io::Write;

use std::collections::HashMap;
use pumpfun::instructions::{Create, Buy, Sell};
use pumpfun::common::stream::{parse_event, PumpFunEvent};

use borsh::BorshDeserialize;
use csv::Writer;


// Graduation threshold (85 SOL in lamports)
const GRADUATION_THRESHOLD: u64 = 85_000_000_000;

// CSV структуры
#[derive(Serialize)]
struct MintRecord {
    token_mint_address: String,
    block_time: i64,
    slot: i64,
    tx_idx: i64,
    creator: String,
    bundle_size: i64,
    gas_used: i64,
    name: String,
    symbol: String,
    url: String,
    decimals: i64,
    init_tx: String,
    has_graduated: bool,
    slot_graduated: Option<i64>,
}

#[derive(Serialize)]
struct TradeRecord {
    slot: i64,
    block_time: i64,
    tx_idx: i64,
    signing_wallet: String,
    direction: String,
    base_coin: String,
    base_coin_amount: i64,
    quote_coin_amount: i64,
    virtual_token_balance_after: i64,
    virtual_sol_balance_after: i64,
}

#[derive(Deserialize, Debug)]
struct PluginConfig {
    log_path: String,
    trades_csv_path: String,
    mints_csv_path: String,
    max_slots_after_mint: Option<u64>, // Максимальное количество слотов после минта для записи торговых событий
    #[serde(flatten)]
    other: serde_json::Value,
}

#[derive(Debug)]
pub struct PumpFunCsvPlugin {
    config: PluginConfig,
    log_file: Arc<Mutex<Option<std::fs::File>>>,
    trades_writer: Arc<Mutex<Option<Writer<std::fs::File>>>>,
    mints_writer: Arc<Mutex<Option<Writer<std::fs::File>>>>,
    virtual_balances: Arc<Mutex<HashMap<String, u64>>>,
    mint_slots: Arc<Mutex<HashMap<String, u64>>>, // Отслеживаем слоты создания токенов
}

impl PumpFunCsvPlugin {
    fn file_log(&self, msg: &str) {
        if let Ok(mut log_opt) = self.log_file.lock() {
            if let Some(ref mut log_file) = *log_opt {
                let _ = writeln!(log_file, "{}", msg);
                let _ = log_file.flush();
            }
        }
    }

    // Простой парсинг инструкций используя готовые структуры
    fn parse_pumpfun_instruction(&self, data: &[u8]) -> Option<String> {
        if data.len() < 8 {
            return None;
        }
        
        let disc = &data[0..8];
        let instruction_data = &data[8..];
        
        if disc == Create::DISCRIMINATOR {
            match Create::try_from_slice(instruction_data) {
                Ok(create_ix) => Some(format!("CREATE name={} symbol={}", create_ix.name, create_ix.symbol)),
                Err(e) => Some(format!("CREATE_PARSE_ERROR: {}", e)),
            }
        } else if disc == Buy::DISCRIMINATOR {
            match Buy::try_from_slice(instruction_data) {
                Ok(buy_ix) => Some(format!("BUY amount={} max_sol={}", buy_ix.amount, buy_ix.max_sol_cost)),
                Err(e) => Some(format!("BUY_PARSE_ERROR: {}", e)),
            }
        } else if disc == Sell::DISCRIMINATOR {
            match Sell::try_from_slice(instruction_data) {
                Ok(sell_ix) => Some(format!("SELL amount={} min_sol={}", sell_ix.amount, sell_ix.min_sol_output)),
                Err(e) => Some(format!("SELL_PARSE_ERROR: {}", e)),
            }
        } else {
            None
        }
    }

    // Запись минта в CSV
    fn write_mint_record(&self, mint_record: &MintRecord) {
        if let Ok(mut writer_opt) = self.mints_writer.lock() {
            if let Some(ref mut writer) = *writer_opt {
                let _ = writer.serialize(mint_record);
                let _ = writer.flush();
            }
        }
    }

    // Запись торговли в CSV
    fn write_trade_record(&self, trade_record: &TradeRecord) {
        if let Ok(mut writer_opt) = self.trades_writer.lock() {
            if let Some(ref mut writer) = *writer_opt {
                let _ = writer.serialize(trade_record);
                let _ = writer.flush();
            }
        }
    }

    // Обновление виртуального баланса
    fn update_virtual_balance(&self, mint: &str, sol_amount: i64, is_buy: bool) -> u64 {
        let mut balances = self.virtual_balances.lock().unwrap();
        let current = balances.get(mint).unwrap_or(&30_000_000_000u64); // 30 SOL base
        let new_balance = if is_buy {
            current + sol_amount as u64
        } else {
            current.saturating_sub(sol_amount as u64)
        };
        balances.insert(mint.to_string(), new_balance);
        new_balance
    }

    // Проверка градуации
    fn check_graduation(&self, mint: &str, virtual_sol_balance: u64, slot: u64) -> bool {
        if virtual_sol_balance >= GRADUATION_THRESHOLD {
            self.file_log(&format!("🎓 GRADUATION mint={} slot={} balance={}", mint, slot, virtual_sol_balance));
            true
        } else {
            false
        }
    }

    // Обработка событий из pumpfun-rs
    fn store_parsed_event(&self, event: &PumpFunEvent, slot: u64, tx_idx: i64, block_time: i64, signature: &str) {
        match event {
            PumpFunEvent::Create(create_event) => {
                // Записываем слот создания токена
                if let Ok(mut mint_slots) = self.mint_slots.lock() {
                    mint_slots.insert(create_event.mint.to_string(), slot);
                }
                
                let mint_record = MintRecord {
                    token_mint_address: create_event.mint.to_string(),
                    block_time,
                    slot: slot as i64,
                    tx_idx,
                    creator: create_event.creator.to_string(),
                    bundle_size: 1,
                    gas_used: 0,
                    name: create_event.name.clone(),
                    symbol: create_event.symbol.clone(),
                    url: create_event.uri.clone(),
                    decimals: 6,
                    init_tx: signature.to_string(),
                    has_graduated: false,
                    slot_graduated: None,
                };
                self.write_mint_record(&mint_record);
                self.file_log(&format!("✅ MINT_CSV {} mint={} slot={}", signature, create_event.mint, slot));
            }
            PumpFunEvent::Trade(trade_event) => {
                // Проверяем, не слишком ли поздно для записи торгового события
                if let Some(max_slots) = self.config.max_slots_after_mint {
                    if let Ok(mint_slots) = self.mint_slots.lock() {
                        if let Some(mint_slot) = mint_slots.get(&trade_event.mint.to_string()) {
                            let slots_after_mint = slot.saturating_sub(*mint_slot);
                            if slots_after_mint > max_slots {
                                self.file_log(&format!("⏰ SKIP_TRADE {} dir={} mint={} sol={} - {} slots after mint (max: {})", 
                                    signature, if trade_event.is_buy { "buy" } else { "sell" }, 
                                    trade_event.mint, trade_event.sol_amount, slots_after_mint, max_slots));
                                return;
                            }
                        }
                    }
                }
                
                let direction = if trade_event.is_buy { "buy" } else { "sell" };
                let virtual_sol_balance = self.update_virtual_balance(
                    &trade_event.mint.to_string(), 
                    trade_event.sol_amount as i64, 
                    trade_event.is_buy
                );
                
                let trade_record = TradeRecord {
                    slot: slot as i64,
                    block_time,
                    tx_idx,
                    signing_wallet: trade_event.user.to_string(),
                    direction: direction.to_string(),
                    base_coin: trade_event.mint.to_string(),
                    base_coin_amount: trade_event.token_amount as i64,
                    quote_coin_amount: trade_event.sol_amount as i64,
                    virtual_token_balance_after: trade_event.virtual_token_reserves as i64,
                    virtual_sol_balance_after: virtual_sol_balance as i64,
                };
                self.write_trade_record(&trade_record);
                self.file_log(&format!("✅ TRADE_CSV {} dir={} mint={} sol={}", signature, direction, trade_event.mint, trade_event.sol_amount));
                
                // Проверяем градуацию
                if self.check_graduation(&trade_event.mint.to_string(), virtual_sol_balance, slot) {
                    self.file_log(&format!("🎓 GRADUATION_DETECTED mint={} slot={}", trade_event.mint, slot));
                }
            }
            PumpFunEvent::Complete(complete_event) => {
                self.file_log(&format!("🏁 COMPLETE_EVENT mint={} slot={}", complete_event.mint, slot));
            }
            PumpFunEvent::SetParams(_) => {
                self.file_log(&format!("⚙️ SET_PARAMS_EVENT {}", signature));
            }
        }
    }



    // Обработка транзакции
    fn process_transaction(&self, info: &ReplicaTransactionInfoVersions, slot: u64) {
        let (signature_str, meta, is_vote, tx_idx) = match info {
            ReplicaTransactionInfoVersions::V0_0_1(info) => {
                (info.signature.to_string(), &info.transaction_status_meta, info.is_vote, 0i64)
            }
            ReplicaTransactionInfoVersions::V0_0_2(info) => {
                (info.signature.to_string(), &info.transaction_status_meta, info.is_vote, 0i64)
            }
            ReplicaTransactionInfoVersions::V0_0_3(info) => {
                (info.signature.to_string(), &info.transaction_status_meta, info.is_vote, 0i64)
            }
        };

        if is_vote {
            return;
        }

        self.file_log(&format!("🔵 TX slot={} sig={} tx_idx={}", slot, &signature_str, tx_idx));

        let block_time = 0i64; // Используем 0 для CSV версии
        let logs = meta.log_messages.clone().unwrap_or_default();

        // Парсим события из логов
        for log in &logs {
            if let Some(data_start) = log.find("Program data: ") {
                let data = &log[data_start + 14..];
                match parse_event(&signature_str, data) {
                    Ok(event) => {
                        self.file_log(&format!("🎉 EVENT_PARSED {} type={:?}", &signature_str, std::mem::discriminant(&event)));
                        self.store_parsed_event(&event, slot, tx_idx, block_time, &signature_str);
                    }
                    Err(e) => {
                        self.file_log(&format!("⚠️ EVENT_PARSE_ERROR {} error={}", &signature_str, e));
                    }
                }
            }
        }
    }
}

impl GeyserPlugin for PumpFunCsvPlugin {
    fn name(&self) -> &'static str {
        "PumpFunCsvPlugin"
    }

    fn on_load(&mut self, config_file: &str, _is_reload: bool) -> PluginResult<()> {
        let config_content = std::fs::read_to_string(config_file)
            .map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        let config_json: serde_json::Value = serde_json::from_str(&config_content)
            .map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        self.config = PluginConfig {
            log_path: config_json["log_path"].as_str().unwrap_or("pumpfun-plugin.log").to_string(),
            trades_csv_path: config_json["trades_csv_path"].as_str().unwrap_or("trades.csv").to_string(),
            mints_csv_path: config_json["mints_csv_path"].as_str().unwrap_or("mints.csv").to_string(),
            max_slots_after_mint: config_json["max_slots_after_mint"].as_u64(),
            other: config_json.clone(),
        };

        // Создаем лог файл
        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.config.log_path)
            .map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        *self.log_file.lock().unwrap() = Some(log_file);
        
        self.file_log("🚀 CSV Plugin loading...");

        // Создаем CSV файлы (удаляем старые если есть)
        let _ = std::fs::remove_file(&self.config.trades_csv_path);
        let _ = std::fs::remove_file(&self.config.mints_csv_path);
        
        let trades_file = OpenOptions::new()
            .create(true)
            .write(true)
            .open(&self.config.trades_csv_path)
            .map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        let mints_file = OpenOptions::new()
            .create(true)
            .write(true)
            .open(&self.config.mints_csv_path)
            .map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        let mut trades_writer = Writer::from_writer(trades_file);
        let mut mints_writer = Writer::from_writer(mints_file);

        // Записываем заголовки только один раз
        trades_writer.write_record(&[
            "slot", "block_time", "tx_idx", "signing_wallet", "direction",
            "base_coin", "base_coin_amount", "quote_coin_amount",
            "virtual_token_balance_after", "virtual_sol_balance_after"
        ]).map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        mints_writer.write_record(&[
            "token_mint_address", "block_time", "slot", "tx_idx", "creator",
            "bundle_size", "gas_used", "name", "symbol", "url",
            "decimals", "init_tx", "has_graduated", "slot_graduated"
        ]).map_err(|e| GeyserPluginError::ConfigFileReadError { msg: e.to_string() })?;

        *self.trades_writer.lock().unwrap() = Some(trades_writer);
        *self.mints_writer.lock().unwrap() = Some(mints_writer);

        self.file_log("✅ CSV Plugin loaded successfully");
        Ok(())
    }

    fn on_unload(&mut self) {
        self.file_log("🛑 CSV Plugin unloading...");
        
        // Закрываем CSV writers
        if let Ok(mut writer_opt) = self.trades_writer.lock() {
            if let Some(writer) = writer_opt.take() {
                let _ = writer.into_inner();
            }
        }
        if let Ok(mut writer_opt) = self.mints_writer.lock() {
            if let Some(writer) = writer_opt.take() {
                let _ = writer.into_inner();
            }
        }
        
        // Закрываем лог файл
        if let Ok(mut log_opt) = self.log_file.lock() {
            *log_opt = None;
        }
    }

    fn update_account(&self, _account: ReplicaAccountInfoVersions, _slot: u64, _is_startup: bool) -> PluginResult<()> {
        Ok(())
    }

    fn notify_end_of_startup(&self) -> PluginResult<()> {
        self.file_log("🎯 Startup complete - ready to receive transactions");
        Ok(())
    }

    fn update_slot_status(&self, slot: u64, _parent: Option<u64>, status: &SlotStatus) -> PluginResult<()> {
        if matches!(status, SlotStatus::Processed) {
            self.file_log(&format!("📍 Slot {} processed", slot));
        }
        Ok(())
    }

    fn notify_transaction(&self, transaction_info: ReplicaTransactionInfoVersions, slot: u64) -> PluginResult<()> {
        self.file_log(&format!("🔔 NOTIFY_TRANSACTION slot={}", slot));
        self.process_transaction(&transaction_info, slot);
        Ok(())
    }

    fn notify_block_metadata(&self, _blockinfo: ReplicaBlockInfoVersions) -> PluginResult<()> {
        Ok(())
    }

    fn account_data_notifications_enabled(&self) -> bool {
        false
    }

    fn transaction_notifications_enabled(&self) -> bool {
        true
    }
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub unsafe extern "C" fn _create_plugin() -> *mut dyn GeyserPlugin {
    let plugin = PumpFunCsvPlugin {
        config: PluginConfig {
            log_path: String::new(),
            trades_csv_path: String::new(),
            mints_csv_path: String::new(),
            other: serde_json::Value::Null,
        },
        log_file: Arc::new(Mutex::new(None)),
        trades_writer: Arc::new(Mutex::new(None)),
        mints_writer: Arc::new(Mutex::new(None)),
        virtual_balances: Arc::new(Mutex::new(HashMap::new())),
    };
    Box::into_raw(Box::new(plugin))
}
