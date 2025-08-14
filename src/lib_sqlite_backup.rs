// src/lib.rs
//! Geyser plugin for Pump.fun events into SQLite

use agave_geyser_plugin_interface::geyser_plugin_interface::{
    GeyserPlugin, GeyserPluginError, ReplicaTransactionInfo, ReplicaTransactionInfoV2, 
    ReplicaTransactionInfoV3, ReplicaTransactionInfoVersions, Result as PluginResult,
    ReplicaAccountInfoVersions, ReplicaEntryInfoVersions, ReplicaBlockInfoVersions, SlotStatus,
};
use rusqlite::Connection;
use std::sync::Mutex;
use std::io;
use std::fs::OpenOptions;
use std::io::Write;
use solana_message::VersionedMessage;
use std::collections::HashMap;
use pumpfun::instructions::{Create, Buy, Sell};
use pumpfun::common::stream::{parse_event, PumpFunEvent, CreateEvent, TradeEvent, CompleteEvent};
use base64::engine::{Engine, general_purpose::STANDARD as BASE64_STANDARD};
use borsh::BorshDeserialize;

// Используем дискриминаторы из библиотеки pumpfun-rs

// --- Graduation threshold (85 SOL in lamports) ---
const GRADUATION_THRESHOLD: u64 = 85_000_000_000;

// Используем стандартный base64 декодер
fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut b64 = input.trim();
    if let Some(rest) = b64.strip_prefix("vdt/") { b64 = rest; }
    BASE64_STANDARD.decode(b64).ok()
}

// Debug helper: decode and scan base64 Program data; return summary string
fn debug_scan_program_data(pd: &str) -> String {
    let mut b64 = pd.trim();
    if let Some(rest) = b64.strip_prefix("vdt/") { b64 = rest; }
    match base64_decode(b64) {
        None => "decode=err".to_string(),
        Some(bytes) => {
            let len = bytes.len();
            let mut head_hex = String::new();
            let show = usize::min(64, bytes.len());
            for i in 0..show { head_hex.push_str(&format!("{:02x}", bytes[i])); }
            let mut buy_at: isize = -1;
            let mut sell_at: isize = -1;
            let mut create_at: isize = -1;
            for pos in 0..=bytes.len().saturating_sub(8) {
                let disc = &bytes[pos..pos+8];
                if buy_at < 0 && disc == Buy::DISCRIMINATOR { buy_at = pos as isize; }
                if sell_at < 0 && disc == Sell::DISCRIMINATOR { sell_at = pos as isize; }
                if create_at < 0 && disc == Create::DISCRIMINATOR { create_at = pos as isize; }
            }
            format!("len={} head={} buy_at={} sell_at={} create_at={}", len, head_hex, buy_at, sell_at, create_at)
        }
    }
}

// Hex of first bytes of decoded program data (for extended logging)
fn program_data_head_hex(pd: &str, max_bytes: usize) -> Option<String> {
    let mut b64 = pd.trim();
    if let Some(rest) = b64.strip_prefix("vdt/") { b64 = rest; }
    let bytes = base64_decode(b64)?;
    let show = usize::min(max_bytes, bytes.len());
    let mut hex = String::with_capacity(show * 2);
    for i in 0..show { hex.push_str(&format!("{:02x}", bytes[i])); }
    Some(hex)
}

// --- Minimal Borsh readers for our types ---
fn read_le_u64(bytes: &[u8], off: &mut usize) -> Option<u64> {
    if *off + 8 > bytes.len() { return None; }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*off..*off+8]);
    *off += 8;
    Some(u64::from_le_bytes(arr))
}

fn read_le_u32(bytes: &[u8], off: &mut usize) -> Option<u32> {
    if *off + 4 > bytes.len() { return None; }
    let mut arr = [0u8; 4];
    arr.copy_from_slice(&bytes[*off..*off+4]);
    *off += 4;
    Some(u32::from_le_bytes(arr))
}

fn read_string(bytes: &[u8], off: &mut usize) -> Option<String> {
    let len = read_le_u32(bytes, off)? as usize;
    if *off + len > bytes.len() { return None; }
    let s = std::str::from_utf8(&bytes[*off..*off+len]).ok()?.to_string();
    *off += len;
    Some(s)
}

fn read_pubkey(bytes: &[u8], off: &mut usize) -> Option<[u8; 32]> {
    if *off + 32 > bytes.len() { return None; }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&bytes[*off..*off+32]);
    *off += 32;
    Some(pk)
}

#[derive(Debug, Clone)]
struct DecodedInstr {
    kind: &'static str,
    amount: Option<u64>,
    other: Option<u64>,
    symbol: Option<String>,
    name: Option<String>,
    uri: Option<String>,
}

fn decode_pumpfun_program_data(pd: &str) -> Option<DecodedInstr> {
    let mut b64 = pd.trim();
    if let Some(rest) = b64.strip_prefix("vdt/") { b64 = rest; }
    let data = base64_decode(b64)?;
    if data.len() < 8 { return None; }
    // If discriminator not at start, scan for it in the buffer
    for pos in 0..=data.len().saturating_sub(8) {
        let disc = &data[pos..pos+8];
        let mut off = pos + 8;
        if disc == Buy::DISCRIMINATOR {
            if let Some(amount) = read_le_u64(&data, &mut off) {
                let max_sol_cost = read_le_u64(&data, &mut off).unwrap_or(0);
                return Some(DecodedInstr { kind: "buy", amount: Some(amount), other: Some(max_sol_cost), symbol: None, name: None, uri: None });
            }
        } else if disc == Sell::DISCRIMINATOR {
            if let Some(amount) = read_le_u64(&data, &mut off) {
                let min_sol_output = read_le_u64(&data, &mut off).unwrap_or(0);
                return Some(DecodedInstr { kind: "sell", amount: Some(amount), other: Some(min_sol_output), symbol: None, name: None, uri: None });
            }
        } else if disc == Create::DISCRIMINATOR {
            let name = read_string(&data, &mut off);
            let symbol = read_string(&data, &mut off);
            let uri = read_string(&data, &mut off);
            let _ = read_pubkey(&data, &mut off);
            return Some(DecodedInstr { kind: "create", amount: None, other: None, symbol, name, uri });
        }
    }
    None
}

#[derive(Debug)]
pub struct PumpFunSqlitePlugin {
    conn: Mutex<Connection>,
    log_file: Mutex<Option<std::fs::File>>,
    idl: Mutex<Option<serde_json::Value>>, 
    slot_block_time: Mutex<HashMap<u64, i64>>, // slot -> block_time
}

impl PumpFunSqlitePlugin {
    /// Create new plugin with initial in-memory DB
    pub fn new() -> Self {
        // open in-memory; replaced in on_load
        let conn = Connection::open_in_memory().unwrap();
        PumpFunSqlitePlugin { conn: Mutex::new(conn), log_file: Mutex::new(None), idl: Mutex::new(None), slot_block_time: Mutex::new(HashMap::new()) }
    }

    /// Возвращает индекс аккаунта по данным IDL для указанной инструкции и имени аккаунта
    fn get_idl_account_index(&self, instruction_name: &str, account_name: &str) -> Option<usize> {
        let guard = self.idl.lock().ok()?;
        let idl = guard.as_ref()?;
        let instructions = idl.get("instructions")?.as_array()?;
        for ins in instructions {
            if ins.get("name").and_then(|v| v.as_str()) == Some(instruction_name) {
                if let Some(accounts) = ins.get("accounts").and_then(|v| v.as_array()) {
                    for (idx, acc) in accounts.iter().enumerate() {
                        if acc.get("name").and_then(|v| v.as_str()) == Some(account_name) {
                            return Some(idx);
                        }
                    }
                }
            }
        }
        None
    }

    /// Parse log messages to extract event fields
    fn parse_logs(&self, logs: &Option<Vec<String>>) -> (String, String, u64, u64, u64, u64, Option<String>) {
        let mut direction = "unknown".to_string();
        let mut base_coin = String::new();
        let mut base_amount = 0_u64;
        let mut quote_amount = 0_u64;
        let mut virt_token = 0_u64;
        let mut virt_sol = 0_u64;
        let mut program_data: Option<String> = None;
        let mut saw_direction = false;
        let mut has_pumpfun = false;

        if let Some(logs) = logs {
            // предварительный проход для Pump.fun
            for log in logs {
                if log.contains("Program 6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P ") {
                    has_pumpfun = true;
                    break;
                }
            }
            for log in logs {
                if log.contains("Instruction: Buy") {
                    direction = "buy".to_string();
                    saw_direction = true;
                } else if log.contains("Instruction: Sell") {
                    direction = "sell".to_string();
                    saw_direction = true;
                } else if let Some(val) = log.strip_prefix("base_coin:") {
                    base_coin = val.trim().to_string();
                } else if let Some(val) = log.strip_prefix("base_coin_amount:") {
                    base_amount = val.trim().parse().unwrap_or(0);
                } else if let Some(val) = log.strip_prefix("quote_coin_amount:") {
                    quote_amount = val.trim().parse().unwrap_or(0);
                } else if let Some(val) = log.strip_prefix("virtual_token_balance_after:") {
                    virt_token = val.trim().parse().unwrap_or(0);
                } else if let Some(val) = log.strip_prefix("virtual_sol_balance_after:") {
                    virt_sol = val.trim().parse().unwrap_or(0);
                } else if log.contains("virtual_token_reserves:") {
                    // из дампа BondingCurveAccount
                    if let Some(idx) = log.find("virtual_token_reserves:") {
                        let tail = &log[idx + "virtual_token_reserves:".len()..];
                        let num_str = tail.trim().trim_end_matches(',');
                        virt_token = num_str.parse().unwrap_or(virt_token);
                    }
                } else if log.contains("virtual_sol_reserves:") {
                    if let Some(idx) = log.find("virtual_sol_reserves:") {
                        let tail = &log[idx + "virtual_sol_reserves:".len()..];
                        let num_str = tail.trim().trim_end_matches(',');
                        virt_sol = num_str.parse().unwrap_or(virt_sol);
                    }
                } else if program_data.is_none() {
                    if let Some(val) = log.strip_prefix("Program data: ") {
                        // захватываем Program data, если уже видели направление или транзакция Pump.fun
                        if saw_direction || has_pumpfun {
                            program_data = Some(val.trim().to_string());
                        }
                    }
                }
            }
        }
        (direction, base_coin, base_amount, quote_amount, virt_token, virt_sol, program_data)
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

    // Сохранение распарсенного события в БД
    fn store_parsed_event(&self, conn: &Connection, event: &PumpFunEvent, slot: u64, tx_idx: i64, block_time: i64, signature: &str) {
        match event {
            PumpFunEvent::Create(create_event) => {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO mints (
                        token_mint_address, block_time, slot, tx_idx, creator,
                        bundle_size, gas_used, name, symbol, url, decimals, init_tx
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                    rusqlite::params![
                        create_event.mint.to_string(),
                        block_time,
                        slot as i64,
                        tx_idx,
                        create_event.creator.to_string(),
                        1,
                        0,
                        create_event.name,
                        create_event.symbol,
                        create_event.uri,
                        6,
                        signature
                    ],
                );
                self.file_log(&format!("✅ MINT_FROM_EVENT {} mint={}", signature, create_event.mint));
            }
            PumpFunEvent::Trade(trade_event) => {
                let direction = if trade_event.is_buy { "buy" } else { "sell" };
                let _ = conn.execute(
                    "INSERT INTO trades (
                        slot, block_time, tx_idx, signing_wallet, direction,
                        base_coin, base_coin_amount, quote_coin_amount,
                        virtual_token_balance_after, virtual_sol_balance_after
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                    rusqlite::params![
                        slot as i64,
                        block_time,
                        tx_idx,
                        trade_event.user.to_string(),
                        direction,
                        trade_event.mint.to_string(),
                        trade_event.token_amount as i64,
                        trade_event.sol_amount as i64,
                        trade_event.virtual_token_reserves as i64,
                        trade_event.virtual_sol_reserves as i64
                    ],
                );
                self.file_log(&format!("✅ TRADE_FROM_EVENT {} dir={} mint={} sol={}", signature, direction, trade_event.mint, trade_event.sol_amount));
                
                // Проверяем градуацию
                if trade_event.virtual_sol_reserves >= GRADUATION_THRESHOLD {
                    let _ = conn.execute(
                        "UPDATE mints SET has_graduated = TRUE, slot_graduated = ? WHERE token_mint_address = ?",
                        rusqlite::params![slot as i64, trade_event.mint.to_string()]
                    );
                    self.file_log(&format!("🎓 GRADUATION_FROM_EVENT mint={} slot={} balance={}", trade_event.mint, slot, trade_event.virtual_sol_reserves));
                }
            }
            PumpFunEvent::Complete(complete_event) => {
                let _ = conn.execute(
                    "UPDATE mints SET has_graduated = TRUE, slot_graduated = ? WHERE token_mint_address = ?",
                    rusqlite::params![slot as i64, complete_event.mint.to_string()]
                );
                self.file_log(&format!("🏁 COMPLETE_EVENT mint={} slot={}", complete_event.mint, slot));
            }
            PumpFunEvent::SetParams(_) => {
                self.file_log(&format!("⚙️ SET_PARAMS_EVENT {}", signature));
            }
        }
    }

    fn file_log(&self, message: &str) {
        if let Ok(mut guard) = self.log_file.lock() {
            if let Some(file) = guard.as_mut() {
                let _ = writeln!(file, "{}", message);
            }
        }
    }

    /// Проверяет и отмечает градуацию токена
    fn check_graduation(&self, mint: &str, virtual_sol_balance: u64, slot: u64) {
        if virtual_sol_balance >= GRADUATION_THRESHOLD {
            let conn = self.conn.lock().unwrap();
            
            // Проверяем, не градуировал ли уже токен
            let already_graduated: bool = conn
                .prepare("SELECT has_graduated FROM mints WHERE token_mint_address = ?1 AND has_graduated = TRUE LIMIT 1")
                .and_then(|mut s| s.exists(rusqlite::params![mint]))
                .unwrap_or(false);
                
            if !already_graduated {
                let _ = conn.execute(
                    "UPDATE mints SET has_graduated = TRUE, slot_graduated = ? WHERE token_mint_address = ?",
                    rusqlite::params![slot as i64, mint]
                );
                
                let sol_amount = virtual_sol_balance as f64 / 1_000_000_000.0;
                self.file_log(&format!("🎉 GRADUATION: Token {} graduated at slot {} with {:.2} SOL", mint, slot, sol_amount));
            }
        }
    }

    /// Вычисляет виртуальный SOL баланс на основе суммы покупок
    fn calculate_virtual_sol_balance(&self, mint: &str, new_sol_amount: u64) -> u64 {
        let conn = self.conn.lock().unwrap();
        
        // Получаем сумму всех покупок для данного токена
        let total_bought: i64 = conn
            .prepare("SELECT COALESCE(SUM(quote_coin_amount), 0) FROM trades WHERE base_coin = ? AND direction = 'buy'")
            .and_then(|mut stmt| {
                stmt.query_row(rusqlite::params![mint], |row| row.get(0))
            })
            .unwrap_or(0);
            
        // Базовый виртуальный баланс (30 SOL) + все покупки + текущая покупка
        const BASE_VIRTUAL_SOL: u64 = 30_000_000_000; // 30 SOL в lamports
        let virtual_balance = BASE_VIRTUAL_SOL + total_bought as u64 + new_sol_amount;
        
        self.file_log(&format!("💰 Virtual SOL calc for {}: base={} + existing={} + new={} = {} SOL", 
            mint, 
            BASE_VIRTUAL_SOL / 1_000_000_000, 
            total_bought / 1_000_000_000, 
            new_sol_amount / 1_000_000_000,
            virtual_balance / 1_000_000_000
        ));
        
        virtual_balance
    }

    // Extract ALL Pump.fun-like instructions by discriminator (no PID requirement) and try to infer mint
    fn extract_all_pumpfun_ix_bytes_v3(
        &self,
        message: &VersionedMessage,
    ) -> Vec<(Vec<u8>, Option<String>)> {
        let mut out: Vec<(Vec<u8>, Option<String>)> = Vec::new();
        match message {
            VersionedMessage::Legacy(msg) => {
                let keys = &msg.account_keys;
                for ix in msg.instructions.iter() {
                    let mut is_pf = false;
                    if ix.data.len() >= 8 {
                        let d = &ix.data[0..8];
                        if d == Buy::DISCRIMINATOR || d == Sell::DISCRIMINATOR || d == Create::DISCRIMINATOR { is_pf = true; }
                        if !is_pf {
                            for pos in 0..=ix.data.len().saturating_sub(8) {
                                let dd = &ix.data[pos..pos+8];
                                if dd == Buy::DISCRIMINATOR || dd == Sell::DISCRIMINATOR || dd == Create::DISCRIMINATOR { is_pf = true; break; }
                            }
                        }
                    }
                    if is_pf {
                        // Извлекаем mint в зависимости от типа операции
                        let mint = if ix.data.len() >= 8 {
                            let disc = &ix.data[0..8];
                            if disc == Create::DISCRIMINATOR {
                                // Для CREATE mint в позиции 0
                                ix.accounts.get(0).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            } else if disc == Buy::DISCRIMINATOR || disc == Sell::DISCRIMINATOR {
                                // Для BUY/SELL mint в позиции 2
                                ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            } else {
                                // Fallback на позицию 2
                                ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            }
                        } else {
                            ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                        };
                        out.push((ix.data.clone(), mint));
                    }
                }
            }
            VersionedMessage::V0(msg) => {
                let keys = &msg.account_keys;
                for ix in msg.instructions.iter() {
                    let mut is_pf = false;
                    if ix.data.len() >= 8 {
                        let d = &ix.data[0..8];
                        if d == Buy::DISCRIMINATOR || d == Sell::DISCRIMINATOR || d == Create::DISCRIMINATOR { is_pf = true; }
                        if !is_pf {
                            for pos in 0..=ix.data.len().saturating_sub(8) {
                                let dd = &ix.data[pos..pos+8];
                                if dd == Buy::DISCRIMINATOR || dd == Sell::DISCRIMINATOR || dd == Create::DISCRIMINATOR { is_pf = true; break; }
                            }
                        }
                    }
                    if is_pf {
                        // Извлекаем mint в зависимости от типа операции
                        let mint = if ix.data.len() >= 8 {
                            let disc = &ix.data[0..8];
                            if disc == Create::DISCRIMINATOR {
                                // Для CREATE mint в позиции 0
                                ix.accounts.get(0).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            } else if disc == Buy::DISCRIMINATOR || disc == Sell::DISCRIMINATOR {
                                // Для BUY/SELL mint в позиции 2
                                ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            } else {
                                // Fallback на позицию 2
                                ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                            }
                        } else {
                            ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
                        };
                        out.push((ix.data.clone(), mint));
                    }
                }
            }
        }
        out
    }

    /// Store a buy/sell event into SQLite for V1
    fn store_event_v1(
        &self,
        info: &ReplicaTransactionInfo,
        slot: u64,
        block_time: Option<i64>,
    ) {
        log::debug!("store_event_v1 start: slot={} sig={} is_vote={}", slot, info.signature, info.is_vote);
        let conn = self.conn.lock().unwrap();
        let signature = info.signature.to_string();
        let signing_wallet = info.transaction.message().account_keys()[0].to_string();
        let meta = info.transaction_status_meta;
        let logs = meta.log_messages.clone();
        
        // TEMP DEBUG: write every transaction
        if let Some(ref logs) = logs {
            log::debug!("Logs for {}: {:?}", signature, logs);
        }
        if let Some(ref logs) = logs {
            self.file_log(&format!("v1 logs {}: {:?}", signature, logs));
        }
        let (direction, base_coin, base_amount, quote_amount, virt_token, virt_sol, program_data) =
            self.parse_logs(&logs);
        if let Some(ref pd) = program_data { self.file_log(&format!("v1 program_data {}: {}", signature, pd)); }
        if let Some(ref pd) = program_data { self.file_log(&format!("v1 pd_scan {}: {}", signature, debug_scan_program_data(pd))); }
        if let Some(ref pd) = program_data {
            if let Some(hex) = program_data_head_hex(pd, 64) {
                self.file_log(&format!("v1 pd_hex_head {}: {}", signature, hex));
            }
        }
        // Попробуем напрямую разобрать инструкции Pump.fun и сохранить каждую BUY/SELL
        let mut processed_any_ix = false;
        {
            const PUMPFUN_ID: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P";
            let msg = info.transaction.message();
            let keys = msg.account_keys();
            for ix in msg.instructions() {
                if let Some(pid) = keys.get(ix.program_id_index as usize) {
                    if pid.to_string() == PUMPFUN_ID {
                        let mint = ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string()).unwrap_or_default();
                        if ix.data.len() >= 8 {
                            let disc = &ix.data[0..8];
                            let mut off = 8usize;
                            if disc == Buy::DISCRIMINATOR || disc == Sell::DISCRIMINATOR {
                                if let Some(amt) = read_le_u64(&ix.data, &mut off) {
                                    let other = read_le_u64(&ix.data, &mut off).unwrap_or(0);
                                    let dir_str = if disc == Buy::DISCRIMINATOR { "buy" } else { "sell" };
                                    let _ = conn.execute(
                                        "INSERT INTO trades (slot, block_time, tx_idx, signing_wallet, direction, base_coin, base_coin_amount, quote_coin_amount, virtual_token_balance_after, virtual_sol_balance_after) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                                        rusqlite::params![slot as i64, block_time.unwrap_or(0), 0_i64, signing_wallet.clone(), dir_str, mint, amt as i64, other as i64, 0_i64, 0_i64],
                                    );
                                    self.file_log(&format!("v1 stored_ix {} dir={} base_amt={} quote_amt={}", signature, dir_str, amt, other));
                                    if dir_str == "buy" && other > 0 {
                                        let virtual_balance = self.calculate_virtual_sol_balance(&mint, other);
                                        self.check_graduation(&mint, virtual_balance, slot);
                                    }
                                    processed_any_ix = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        if processed_any_ix { return; }
        // Try decode program data
        let mut direction = direction;
        let mut base_coin = base_coin;
        let mut base_amount = base_amount;
        let mut quote_amount = quote_amount;
        if let Some(ref pd) = program_data {
            if let Some(di) = decode_pumpfun_program_data(pd) {
                if direction == "unknown" { direction = di.kind.to_string(); }
                if let Some(amt) = di.amount { base_amount = amt; }
                if let Some(o) = di.other { quote_amount = o; }
                if let Some(ref sym) = di.symbol { if base_coin.is_empty() { base_coin = sym.clone(); } }
            } else {
                self.file_log(&format!("v1 decode_failed {}", signature));
            }
        }
        // В trades сохраняем ТОЛЬКО buy/sell. Любые иные (включая create/unknown) пропускаем.
        // В V1: сохраняем только buy/sell (create в V1 не обрабатываем как trade)
        if direction != "buy" && direction != "sell" { return; }
        
        // Дополнительная проверка: не сохраняем create операции в trades
        if direction == "create" {
            self.file_log(&format!("v1 skip create {}: saving only to mints table", signature));
            return;
        }

        if let Err(e) = conn.execute(
            "INSERT INTO trades (
                slot,
                block_time,
                tx_idx,
                signing_wallet,
                direction,
                base_coin,
                base_coin_amount,
                quote_coin_amount,
                virtual_token_balance_after,
                virtual_sol_balance_after
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                slot as i64,
                block_time.unwrap_or(0),
                0_i64,
                signing_wallet,
                direction.clone(),
                base_coin.clone(),
                base_amount as i64,
                quote_amount as i64,
                virt_token as i64,
                virt_sol as i64,
            ],
        ) {
            log::error!("Failed to store trade event: {e}");
        } else {
            self.file_log(&format!("v1 stored {} dir={} base_amt={} quote_amt={}", signature, direction, base_amount, quote_amount));
            
            // Проверяем градуацию после каждой покупки
            if !base_coin.is_empty() && direction == "buy" && quote_amount > 0 {
                let virtual_balance = self.calculate_virtual_sol_balance(&base_coin, quote_amount);
                self.check_graduation(&base_coin, virtual_balance, slot);
            }
        }
    }

    /// Store a buy/sell event into SQLite for V2
    fn store_event_v2(
        &self,
        info: &ReplicaTransactionInfoV2,
        slot: u64,
        block_time: Option<i64>,
    ) {
        log::debug!("store_event_v2 start: slot={} sig={} is_vote={}", slot, info.signature, info.is_vote);
        let conn = self.conn.lock().unwrap();
        let signature = info.signature.to_string();
        let account_keys = info.transaction.message().account_keys();
        let signing_wallet = account_keys.get(0).map(|k| k.to_string()).unwrap_or_default();
        self.file_log(&format!("account_keys_len={} first_key={}", account_keys.len(), signing_wallet));
        let meta = info.transaction_status_meta;
        let logs = meta.log_messages.clone();
        let tx_idx: i64 = info.index as i64;
        
        // TEMP DEBUG V2: write every transaction
        if let Some(ref logs) = logs {
            log::debug!("Logs for {}: {:?}", signature, logs);
        }
        if let Some(ref logs) = logs {
            self.file_log(&format!("v2 logs {}: {:?}", signature, logs));
        }
        let (direction, base_coin, base_amount, quote_amount, virt_token, virt_sol, program_data) =
            self.parse_logs(&logs);
        if let Some(ref pd) = program_data { self.file_log(&format!("v2 program_data {}: {}", signature, pd)); }
        if let Some(ref pd) = program_data { self.file_log(&format!("v2 pd_scan {}: {}", signature, debug_scan_program_data(pd))); }
        if let Some(ref pd) = program_data {
            if let Some(hex) = program_data_head_hex(pd, 64) {
                self.file_log(&format!("v2 pd_hex_head {}: {}", signature, hex));
            }
        }
        // Попробуем напрямую разобрать инструкции Pump.fun и сохранить каждую BUY/SELL
        let mut processed_any_ix = false;
        {
            const PUMPFUN_ID: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P";
            let msg = info.transaction.message();
            let keys = msg.account_keys();
            for ix in msg.instructions() {
                if let Some(pid) = keys.get(ix.program_id_index as usize) {
                    if pid.to_string() == PUMPFUN_ID {
                        let mint = ix.accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string()).unwrap_or_default();
                        if ix.data.len() >= 8 {
                            let disc = &ix.data[0..8];
                            let mut off = 8usize;
                            if disc == Buy::DISCRIMINATOR || disc == Sell::DISCRIMINATOR {
                                if let Some(amt) = read_le_u64(&ix.data, &mut off) {
                                    let other = read_le_u64(&ix.data, &mut off).unwrap_or(0);
                                    let dir_str = if disc == Buy::DISCRIMINATOR { "buy" } else { "sell" };
                                    let _ = conn.execute(
                                        "INSERT INTO trades (slot, block_time, tx_idx, signing_wallet, direction, base_coin, base_coin_amount, quote_coin_amount, virtual_token_balance_after, virtual_sol_balance_after) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                                        rusqlite::params![slot as i64, block_time.unwrap_or(0), tx_idx, signing_wallet.clone(), dir_str, mint, amt as i64, other as i64, 0_i64, 0_i64],
                                    );
                                    self.file_log(&format!("v2 stored_ix {} dir={} base_amt={} quote_amt={}", signature, dir_str, amt, other));
                                    if dir_str == "buy" && other > 0 {
                                        let virtual_balance = self.calculate_virtual_sol_balance(&mint, other);
                                        self.check_graduation(&mint, virtual_balance, slot);
                                    }
                                    processed_any_ix = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        if processed_any_ix { return; }
        let mut direction = direction;
        let mut base_coin = base_coin;
        let mut base_amount = base_amount;
        let mut quote_amount = quote_amount;
        if let Some(ref pd) = program_data {
            if let Some(di) = decode_pumpfun_program_data(pd) {
                if direction == "unknown" { direction = di.kind.to_string(); }
                if let Some(amt) = di.amount { base_amount = amt; }
                if let Some(o) = di.other { quote_amount = o; }
                if let Some(ref sym) = di.symbol { if base_coin.is_empty() { base_coin = sym.clone(); } }
                self.file_log(&format!("v2 decoded kind={} amount={} other={}", di.kind, di.amount.unwrap_or(0), di.other.unwrap_or(0)));
            } else {
                self.file_log(&format!("v2 decode_failed {}", signature));
            }
        }
        // В trades сохраняем ТОЛЬКО buy/sell. Любые иные (включая create/unknown) пропускаем.
        if direction != "buy" && direction != "sell" { return; }
        
        // Дополнительная проверка: не сохраняем create операции в trades
        if direction == "create" {
            self.file_log(&format!("v2 skip create {}: saving only to mints table", signature));
            return;
        }

        if let Err(e) = conn.execute(
            "INSERT INTO trades (
                slot,
                block_time,
                tx_idx,
                signing_wallet,
                direction,
                base_coin,
                base_coin_amount,
                quote_coin_amount,
                virtual_token_balance_after,
                virtual_sol_balance_after
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                slot as i64,
                block_time.unwrap_or(0),
                tx_idx,
                signing_wallet,
                direction.clone(),
                base_coin.clone(),
                base_amount as i64,
                quote_amount as i64,
                virt_token as i64,
                virt_sol as i64,
            ],
        ) {
            log::error!("Failed to store trade event: {e}");
        } else {
            self.file_log(&format!("v2 stored {} dir={} base_amt={} quote_amt={}", signature, direction, base_amount, quote_amount));
            
            // Проверяем градуацию после каждой покупки
            if !base_coin.is_empty() && direction == "buy" && quote_amount > 0 {
                let virtual_balance = self.calculate_virtual_sol_balance(&base_coin, quote_amount);
                self.check_graduation(&base_coin, virtual_balance, slot);
            }
        }
    }

    /// Store a buy/sell event into SQLite for V3
    fn store_event_v3(
        &self,
        info: &ReplicaTransactionInfoV3,
        slot: u64,
        block_time: Option<i64>,
    ) {
        let conn = self.conn.lock().unwrap();
        let signature = info.signature.to_string();
        let tx_idx: i64 = info.index as i64;
        log::debug!("store_event_v3 start: slot={} sig={}", slot, signature);
        self.file_log(&format!("📥 STORE_V3_START slot={} sig={} tx_idx={}", slot, signature, tx_idx));

        let meta = info.transaction_status_meta;
        let logs = meta.log_messages.clone();
        if let Some(ref logs) = logs {
            self.file_log(&format!("v3 logs {}: {:?}", signature, logs));
        }
        let (direction0, base_coin0, base_amount0, quote_amount0, virt_token, virt_sol, program_data) =
            self.parse_logs(&logs);
        if let Some(ref pd) = program_data { self.file_log(&format!("v3 program_data {}: {}", signature, pd)); }
        if let Some(ref pd) = program_data { self.file_log(&format!("v3 pd_scan {}: {}", signature, debug_scan_program_data(pd))); }
        if let Some(ref pd) = program_data {
            if let Some(hex) = program_data_head_hex(pd, 64) {
                self.file_log(&format!("v3 pd_hex_head {}: {}", signature, hex));
            }
        }
        let mut direction = direction0;
        let mut base_coin = base_coin0;
        let mut base_amount = base_amount0;
        let mut quote_amount = quote_amount0;

        // New: parse ALL Pump.fun instructions directly for V3 and persist each BUY/SELL
        let mut processed_any_ix = false;
        let all_ix = self.extract_all_pumpfun_ix_bytes_v3(&info.transaction.message);
        if !all_ix.is_empty() {
            for (ix_data, mint_opt) in all_ix.iter() {
                // Парсим инструкцию используя готовые структуры
                if let Some(parsed_info) = self.parse_pumpfun_instruction(ix_data) {
                    self.file_log(&format!("🔧 PARSED_IX {} info={}", signature, parsed_info));
                }
                let mut local_direction = String::from("unknown");
                let mut local_base_coin = if !base_coin.is_empty() { base_coin.clone() } else { String::new() };
                if local_base_coin.is_empty() {
                    if let Some(m) = mint_opt { local_base_coin = m.clone(); self.file_log(&format!("v3 mint {}: {}", signature, local_base_coin)); }
                    if local_base_coin.is_empty() {
                        // Попробуем вытащить индекс mint из IDL (buy.mint / sell.mint)
                        let acc_idx = if &ix_data[0..8] == &Buy::DISCRIMINATOR { self.get_idl_account_index("buy", "mint") } else if &ix_data[0..8] == &Sell::DISCRIMINATOR { self.get_idl_account_index("sell", "mint") } else { None };
                        if let Some(idx) = acc_idx {
                            match &info.transaction.message {
                                VersionedMessage::Legacy(m) => { if let Some(k) = m.account_keys.get(idx) { local_base_coin = k.to_string(); } },
                                VersionedMessage::V0(m) => { if let Some(k) = m.account_keys.get(idx) { local_base_coin = k.to_string(); } },
                            }
                        }
                    }
                }
                let mut off = 8usize;
                if ix_data.len() >= 8 {
                    let disc = &ix_data[0..8];
                    if disc == Create::DISCRIMINATOR {
                        // decode name/symbol/uri and insert mint
                        let mut off2 = 8usize;
                        let name = read_string(ix_data, &mut off2).unwrap_or_default();
                        let symbol_dec = read_string(ix_data, &mut off2).unwrap_or_default();
                        let url = read_string(ix_data, &mut off2).unwrap_or_default();
                        let creator = match &info.transaction.message {
                            VersionedMessage::Legacy(m) => m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(),
                            VersionedMessage::V0(m) => m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(),
                        };
                        let bundle_size: i64 = 1;
                        let gas_used: i64 = info.transaction_status_meta.compute_units_consumed.unwrap_or(0) as i64;
                        let bt = block_time.unwrap_or(0);
                        let mint_addr = local_base_coin.clone();
                        self.insert_mint_creation(&conn, &mint_addr, bt, slot as i64, tx_idx, &creator, bundle_size, gas_used, &name, &symbol_dec, &url, &signature);
                        continue;
                    } else if disc == Buy::DISCRIMINATOR || disc == Sell::DISCRIMINATOR {
                        if let Some(amt) = read_le_u64(ix_data, &mut off) {
                            let other = read_le_u64(ix_data, &mut off).unwrap_or(0);
                            let (dir_str, base_amt, quote_amt) = if disc == Buy::DISCRIMINATOR {
                                ("buy", amt, other)
                            } else { ("sell", amt, other) };
                            local_direction = dir_str.to_string();
                            // insert trade row for this instruction
                            let _ = conn.execute(
                                "INSERT INTO trades (
                                    slot,
                                    block_time,
                                    tx_idx,
                                    signing_wallet,
                                    direction,
                                    base_coin,
                                    base_coin_amount,
                                    quote_coin_amount,
                                    virtual_token_balance_after,
                                    virtual_sol_balance_after
                                ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                                rusqlite::params![
                                    slot as i64,
                                    block_time.unwrap_or(0),
                                    tx_idx,
                                    match &info.transaction.message { VersionedMessage::Legacy(m)=> m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(), VersionedMessage::V0(m)=> m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default() },
                                    local_direction.clone(),
                                    local_base_coin.clone(),
                                    base_amt as i64,
                                    quote_amt as i64,
                                    virt_token as i64,
                                    virt_sol as i64,
                                ],
                            );
                            self.file_log(&format!("v3 stored_ix {} dir={} mint={} base_amt={} quote_amt={}", signature, local_direction, local_base_coin, base_amt, quote_amt));
                            // graduation check for buys
                            if local_direction == "buy" && quote_amt > 0 {
                                let virtual_balance = self.calculate_virtual_sol_balance(&local_base_coin, quote_amt);
                                self.check_graduation(&local_base_coin, virtual_balance, slot);
                            }
                            processed_any_ix = true;
                        }
                    } else {
                        // deep scan inside ix_data
                        for pos in 0..=ix_data.len().saturating_sub(8) {
                            let d = &ix_data[pos..pos+8];
                            if d == Buy::DISCRIMINATOR || d == Sell::DISCRIMINATOR {
                                let mut off2 = pos + 8;
                                if let Some(amt) = read_le_u64(ix_data, &mut off2) {
                                    let other = read_le_u64(ix_data, &mut off2).unwrap_or(0);
                                    let dir_str = if d == Buy::DISCRIMINATOR { "buy" } else { "sell" };
                                    let _ = conn.execute(
                                        "INSERT INTO trades (
                                            slot, block_time, tx_idx, signing_wallet, direction, base_coin,
                                            base_coin_amount, quote_coin_amount, virtual_token_balance_after, virtual_sol_balance_after
                                        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                                        rusqlite::params![
                                            slot as i64,
                                            block_time.unwrap_or(0),
                                            tx_idx,
                                            match &info.transaction.message { VersionedMessage::Legacy(m)=> m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(), VersionedMessage::V0(m)=> m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default() },
                                            dir_str,
                                            local_base_coin.clone(),
                                            amt as i64,
                                            other as i64,
                                            virt_token as i64,
                                            virt_sol as i64,
                                        ],
                                    );
                                    self.file_log(&format!("v3 stored_ix_scanned {} dir={} mint={} base_amt={} quote_amt={}", signature, dir_str, local_base_coin, amt, other));
                                    if dir_str == "buy" && other > 0 {
                                        let virtual_balance = self.calculate_virtual_sol_balance(&local_base_coin, other);
                                        self.check_graduation(&local_base_coin, virtual_balance, slot);
                                    }
                                    processed_any_ix = true;
                                }
                                break;
                            }
                        }
                    }
                }
            }
        } else {
            // fallback to program_data decoding attempt
            if let Some(ref pd) = program_data {
                if let Some(di) = decode_pumpfun_program_data(pd) {
                    if direction == "unknown" { direction = di.kind.to_string(); }
                    if let Some(amt) = di.amount { base_amount = amt; }
                    if let Some(o) = di.other { quote_amount = o; }
                    if let Some(ref sym) = di.symbol { if base_coin.is_empty() { base_coin = sym.clone(); } }
                    if di.kind == "create" {
                        let name = di.name.clone().unwrap_or_default();
                        let symbol_dec = di.symbol.clone().unwrap_or_default();
                        let uri = di.uri.clone().unwrap_or_default();
                        let bt = block_time.unwrap_or(0);
                        // signature доступен выше
                        let _ = bt; // нет сигнатуры тут
                    }
                    self.file_log(&format!("v3 decoded kind={} amount={} other={}", di.kind, di.amount.unwrap_or(0), di.other.unwrap_or(0)));
                } else {
                    self.file_log(&format!("v3 decode_failed {}", signature));
                }
            }
        }
        // If we processed any ix and inserted rows already, stop here to avoid duplicate single-row insert below
        if processed_any_ix { return; }
        // signing wallet: первый ключ сообщения
        let signing_wallet = match &info.transaction.message {
            VersionedMessage::Legacy(m) => m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(),
            VersionedMessage::V0(m) => m.account_keys.get(0).map(|k| k.to_string()).unwrap_or_default(),
        };

        // В trades сохраняем ТОЛЬКО buy/sell. Любые иные (включая create/unknown) пропускаем.
        if direction != "buy" && direction != "sell" { return; }
        
        // Дополнительная проверка: не сохраняем create операции в trades
        if direction == "create" {
            self.file_log(&format!("v3 skip create {}: saving only to mints table", signature));
            return;
        }

        if let Err(e) = conn.execute(
            "INSERT INTO trades (
                slot,
                block_time,
                tx_idx,
                signing_wallet,
                direction,
                base_coin,
                base_coin_amount,
                quote_coin_amount,
                virtual_token_balance_after,
                virtual_sol_balance_after
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            rusqlite::params![
                slot as i64,
                block_time.unwrap_or(0),
                tx_idx,
                signing_wallet,
                direction.clone(),
                base_coin.clone(),
                base_amount as i64,
                quote_amount as i64,
                virt_token as i64,
                virt_sol as i64,
            ],
        ) {
            log::error!("Failed to store trade event (v3): {e}");
        } else {
            self.file_log(&format!("v3 stored {} dir={} base_amt={} quote_amt={}", signature, direction, base_amount, quote_amount));
            
            // Проверяем градуацию после каждой покупки
            if !base_coin.is_empty() && direction == "buy" && quote_amount > 0 {
                let virtual_balance = self.calculate_virtual_sol_balance(&base_coin, quote_amount);
                self.check_graduation(&base_coin, virtual_balance, slot);
            }
        }
    }

    fn insert_mint_if_absent(
        &self,
        conn: &Connection,
        token_mint_address: &str,
        decimals: i64,
        name: &str,
        symbol: &str,
        token_uri: &str,
        created_at: i64,
        init_tx: &str,
    ) {
        if token_mint_address.is_empty() { return; }
        let exists: bool = conn
            .prepare("SELECT 1 FROM mints WHERE token_mint_address = ?1 LIMIT 1")
            .and_then(|mut s| s.exists(rusqlite::params![token_mint_address]))
            .unwrap_or(false);
        if exists { return; }
        let _ = conn.execute(
            "INSERT INTO mints (
                token_mint_address,
                decimals,
                name,
                symbol,
                token_uri,
                created_at,
                init_tx
            ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            rusqlite::params![
                token_mint_address,
                decimals,
                name,
                symbol,
                token_uri,
                created_at,
                init_tx,
            ],
        );
        self.file_log(&format!("mint saved {} {} {}", token_mint_address, symbol, name));
    }

    fn insert_mint_creation(
        &self,
        conn: &Connection,
        token_mint_address: &str,
        block_time: i64,
        slot: i64,
        tx_idx: i64,
        creator: &str,
        bundle_size: i64,
        gas_used: i64,
        name: &str,
        symbol: &str,
        url: &str,
        signature: &str,
    ) {
        if token_mint_address.is_empty() { return; }
        let exists: bool = conn
            .prepare("SELECT 1 FROM mints WHERE token_mint_address = ?1 LIMIT 1")
            .and_then(|mut s| s.exists(rusqlite::params![token_mint_address]))
            .unwrap_or(false);
        if exists { return; }
        let decimals = 6_i64; // Pump.fun стандартно использует 6 decimals
        let _ = conn.execute(
            "INSERT INTO mints (
                token_mint_address,
                block_time,
                slot,
                tx_idx,
                creator,
                bundle_size,
                gas_used,
                name,
                symbol,
                url,
                decimals,
                init_tx
            ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            rusqlite::params![
                token_mint_address,
                block_time,
                slot,
                tx_idx,
                creator,
                bundle_size,
                gas_used,
                name,
                symbol,
                url,
                decimals,
                signature,
            ],
        );
        self.file_log(&format!("mint created {} {} {} decimals={} init_tx={}", token_mint_address, symbol, name, decimals, signature));
    }
}

impl Default for PumpFunSqlitePlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl GeyserPlugin for PumpFunSqlitePlugin {
    fn setup_logger(&self, logger: &'static dyn log::Log, level: log::LevelFilter) -> PluginResult<()> {
        log::set_max_level(level);
        if let Err(err) = log::set_logger(logger) {
            return Err(GeyserPluginError::Custom(Box::new(err)));
        }
        self.file_log("setup_logger: installed logger");
        Ok(())
    }

    fn name(&self) -> &'static str {
        "geyser_plugin_pumpfun_sqlite"
    }

    fn on_load(&mut self, config_file: &str, _is_startup: bool) -> PluginResult<()> {
        let log_path = std::fs::read_to_string(config_file)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.get("log_path").and_then(|p| p.as_str()).map(|s| s.to_string()))
            .unwrap_or_else(|| "pumpfun-plugin.log".to_string());
        if let Ok(file) = OpenOptions::new().create(true).append(true).open(&log_path) {
            *self.log_file.lock().map_err(|e| {
                GeyserPluginError::Custom(Box::new(io::Error::other(format!("lock log file: {e}"))))
            })? = Some(file);
        }
        self.file_log("on_load: logger initialized");
        self.file_log(&format!("on_load: config_file={}", config_file));
 
        // load IDL (optional)
        let idl_root = std::fs::read_to_string(config_file)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.get("idl_root").and_then(|p| p.as_str()).map(|s| s.to_string()));
        if let Some(root) = idl_root {
            // try common locations
            let candidates = [
                format!("{}/target/idl/pumpfun.json", root),
                format!("{}/idl/pumpfun.json", root),
                root.clone(),
            ];
            let mut loaded = false;
            for path in candidates.iter() {
                let p = std::path::Path::new(path);
                let idl_path = if p.is_dir() {
                    let p1 = p.join("target/idl/pumpfun.json");
                    if p1.exists() { p1 } else { p.join("idl/pumpfun.json") }
                } else {
                    p.to_path_buf()
                };
                if idl_path.exists() {
                    match std::fs::read_to_string(&idl_path) {
                        Ok(txt) => match serde_json::from_str::<serde_json::Value>(&txt) {
                            Ok(json) => {
                                if let Ok(mut g) = self.idl.lock() { *g = Some(json); }
                                self.file_log(&format!("on_load: IDL loaded from {}", idl_path.display()));
                                loaded = true;
                                break;
                            }
                            Err(e) => {
                                self.file_log(&format!("on_load: failed to parse IDL {}: {}", idl_path.display(), e));
                            }
                        },
                        Err(e) => {
                            self.file_log(&format!("on_load: failed to read IDL {}: {}", idl_path.display(), e));
                        }
                    }
                }
            }
            if !loaded { self.file_log(&format!("on_load: IDL not found under root {}", root)); }
        }

        // open persistent database
        let db_path = std::fs::read_to_string(config_file)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.get("db_path").and_then(|p| p.as_str()).map(|s| s.to_string()))
            .unwrap_or_else(|| "pumpfun.db".to_string());
        self.file_log(&format!("on_load: db_path={}", db_path));
        let conn = Connection::open(&db_path).map_err(|e| {
            GeyserPluginError::ConfigFileOpenError(io::Error::other(e.to_string()))
        })?;
        // ensure minimal table exists or migrate
        {
            let desired = [
                "slot", "block_time", "tx_idx", "signing_wallet", "direction", "base_coin",
                "base_coin_amount", "quote_coin_amount", "virtual_token_balance_after", "virtual_sol_balance_after",
            ];
            let mut need_migrate = true;
            if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(trades)") {
                if let Ok(mut rows) = stmt.query([]) {
                    let mut cols: Vec<String> = Vec::new();
                    while let Ok(Some(row)) = rows.next() {
                        let col_name: String = row.get(1).unwrap_or_default();
                        cols.push(col_name);
                    }
                    let mut sorted = cols.clone();
                    sorted.sort();
                    let mut desired_vec: Vec<String> = desired.iter().map(|s| s.to_string()).collect();
                    desired_vec.sort();
                    if !cols.is_empty() && sorted == desired_vec { need_migrate = false; }
                }
            }
            if need_migrate {
                // create new table and copy if old exists
                conn.execute_batch(
                    "CREATE TABLE IF NOT EXISTS trades_new (
                        slot INTEGER,
                        block_time INTEGER,
                        tx_idx INTEGER,
                        signing_wallet TEXT,
                        direction TEXT,
                        base_coin TEXT,
                        base_coin_amount INTEGER,
                        quote_coin_amount INTEGER,
                        virtual_token_balance_after INTEGER,
                        virtual_sol_balance_after INTEGER
                    );"
                ).map_err(|e| GeyserPluginError::Custom(Box::new(e)))?;
                // check if old trades exists
                let old_exists: bool = conn.prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name='trades'")
                    .and_then(|mut s| s.exists([])).unwrap_or(false);
                if old_exists {
                    let _ = conn.execute(
                        "INSERT INTO trades_new (
                            block_time, slot, tx_idx, signing_wallet, direction, base_coin,
                            base_coin_amount, quote_coin_amount, virtual_token_balance_after, virtual_sol_balance_after
                        )
                        SELECT 
                            COALESCE(block_time,0), slot, COALESCE(tx_idx,0), signing_wallet, direction, base_coin,
                            base_coin_amount, quote_coin_amount, virtual_token_balance_after, virtual_sol_balance_after
                        FROM trades",
                        [],
                    );
                    let _ = conn.execute("DROP TABLE trades", []);
                }
                let _ = conn.execute("ALTER TABLE trades_new RENAME TO trades", []);
                self.file_log("on_load: migrated trades schema to minimal set of columns");
            }
        }
        // ensure mints table exists with desired schema; migrate if mismatched
        {
            let desired = [
                "token_mint_address", "block_time", "slot", "tx_idx", "creator", "bundle_size", "gas_used", "name", "symbol", "url", "decimals", "init_tx", "has_graduated", "slot_graduated",
            ];
            let mut need_migrate = true;
            if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(mints)") {
                if let Ok(mut rows) = stmt.query([]) {
                    let mut cols: Vec<String> = Vec::new();
                    while let Ok(Some(row)) = rows.next() {
                        let col_name: String = row.get(1).unwrap_or_default();
                        cols.push(col_name);
                    }
                    let mut sorted = cols.clone();
                    sorted.sort();
                    let mut desired_vec: Vec<String> = desired.iter().map(|s| s.to_string()).collect();
                    desired_vec.sort();
                    if !cols.is_empty() && sorted == desired_vec { need_migrate = false; }
                }
            }
            if need_migrate {
                conn.execute_batch(
                    "CREATE TABLE IF NOT EXISTS mints_new (
                        token_mint_address TEXT PRIMARY KEY,
                        block_time INTEGER,
                        slot INTEGER,
                        tx_idx INTEGER,
                        creator TEXT,
                        bundle_size INTEGER,
                        gas_used INTEGER,
                        name TEXT,
                        symbol TEXT,
                        url TEXT,
                        decimals INTEGER DEFAULT 6,
                        init_tx TEXT,
                        has_graduated BOOLEAN DEFAULT FALSE,
                        slot_graduated INTEGER
                    );"
                ).map_err(|e| GeyserPluginError::Custom(Box::new(e)))?;
                let old_exists: bool = conn.prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name='mints'")
                    .and_then(|mut s| s.exists([])).unwrap_or(false);
                if old_exists {
                    // best-effort migrate columns that we may have had earlier
                    let _ = conn.execute(
                        "INSERT OR IGNORE INTO mints_new (
                            token_mint_address, block_time, slot, tx_idx, creator, bundle_size, gas_used, name, symbol, url, decimals, init_tx, has_graduated, slot_graduated
                        )
                        SELECT 
                            token_mint_address, 
                            COALESCE(block_time, 0), 
                            COALESCE(slot, 0), 
                            COALESCE(tx_idx, 0), 
                            COALESCE(creator, ''), 
                            COALESCE(bundle_size, 1), 
                            COALESCE(gas_used, 0), 
                            COALESCE(name, ''), 
                            COALESCE(symbol, ''), 
                            COALESCE(url, COALESCE(token_uri, '')), 
                            COALESCE(decimals, 6), 
                            COALESCE(init_tx, ''), 
                            COALESCE(has_graduated, FALSE), 
                            slot_graduated 
                        FROM mints",
                        [],
                    );
                    let _ = conn.execute("DROP TABLE mints", []);
                }
                let _ = conn.execute("ALTER TABLE mints_new RENAME TO mints", []);
                self.file_log("on_load: ensured mints schema");
            }
        }
        *self.conn.lock().map_err(|e| {
            GeyserPluginError::Custom(Box::new(io::Error::other(
                format!("Failed to lock connection mutex: {e}")
            )))
        })? = conn;
        Ok(())
    }

    fn update_account(
        &self,
        account: ReplicaAccountInfoVersions<'_>,
        slot: u64,
        is_startup: bool,
    ) -> PluginResult<()> {
        match account {
            ReplicaAccountInfoVersions::V0_0_1(acc) => {
                self.file_log(&format!(
                    "update_account V1: slot={} is_startup={} pubkey_len={} owner_len={}",
                    slot, is_startup, acc.pubkey.len(), acc.owner.len()
                ));
            }
            ReplicaAccountInfoVersions::V0_0_2(acc) => {
                self.file_log(&format!(
                    "update_account V2: slot={} is_startup={} pubkey_len={} owner_len={} sig_present={}",
                    slot, is_startup, acc.pubkey.len(), acc.owner.len(), acc.txn_signature.is_some()
                ));
            }
            ReplicaAccountInfoVersions::V0_0_3(acc) => {
                self.file_log(&format!(
                    "update_account V3: slot={} is_startup={} pubkey_len={} owner_len={} txn_present={}",
                    slot, is_startup, acc.pubkey.len(), acc.owner.len(), acc.txn.is_some()
                ));
            }
        }
        Ok(())
    }

    fn notify_end_of_startup(&self) -> PluginResult<()> {
        self.file_log("notify_end_of_startup");
        Ok(())
    }

    fn update_slot_status(&self, slot: u64, parent: Option<u64>, status: &SlotStatus) -> PluginResult<()> {
        self.file_log(&format!(
            "update_slot_status: slot={} parent={:?} status={}",
            slot, parent, status.as_str()
        ));
        Ok(())
    }

    fn notify_transaction(
        &self,
        tx_versions: ReplicaTransactionInfoVersions<'_>,
        slot: u64,
    ) -> PluginResult<()> {
        // достаём block_time для слота, если есть
        let bt = self.slot_block_time.lock().ok().and_then(|m| m.get(&slot).cloned());
        match tx_versions {
            ReplicaTransactionInfoVersions::V0_0_1(info) => {
                if info.is_vote { return Ok(()); }
                self.file_log(&format!("🔵 V1_TX {} slot={} is_vote={}", info.signature, slot, info.is_vote));
                let msg = info.transaction.message();
                self.file_log(&format!("V1 overview {}: keys={} ix_count={}", info.signature, msg.account_keys().len(), msg.instructions().len()));
                self.store_event_v1(info, slot, bt);
            }
            ReplicaTransactionInfoVersions::V0_0_2(info) => {
                if info.is_vote { return Ok(()); }
                self.file_log(&format!("🟡 V2_TX {} slot={} is_vote={}", info.signature, slot, info.is_vote));
                let msg = info.transaction.message();
                self.file_log(&format!("V2 overview {}: keys={} ix_count={}", info.signature, msg.account_keys().len(), msg.instructions().len()));
                self.store_event_v2(info, slot, bt);
            }
            ReplicaTransactionInfoVersions::V0_0_3(info) => {
                if info.is_vote { return Ok(()); }
                self.file_log(&format!("🟢 V3_TX {} slot={} is_vote={}", info.signature, slot, info.is_vote));
                self.store_event_v3(info, slot, bt);
            }
        };
        Ok(())
    }

    fn notify_entry(&self, entry: ReplicaEntryInfoVersions<'_>) -> PluginResult<()> {
        match entry {
            ReplicaEntryInfoVersions::V0_0_1(e) => {
                self.file_log(&format!(
                    "notify_entry V1: slot={} index={} executed_txn_count={}",
                    e.slot, e.index, e.executed_transaction_count
                ));
            }
            ReplicaEntryInfoVersions::V0_0_2(e) => {
                self.file_log(&format!(
                    "notify_entry V2: slot={} index={} executed_txn_count={} start_tx_index={}",
                    e.slot, e.index, e.executed_transaction_count, e.starting_transaction_index
                ));
            }
        }
        Ok(())
    }

    fn notify_block_metadata(&self, blockinfo: ReplicaBlockInfoVersions<'_>) -> PluginResult<()> {
        match blockinfo {
            ReplicaBlockInfoVersions::V0_0_1(b) => {
                if let Some(bt) = b.block_time { if let Ok(mut m) = self.slot_block_time.lock() { m.insert(b.slot, bt); } }
            }
            ReplicaBlockInfoVersions::V0_0_2(b) => {
                if let Some(bt) = b.block_time { if let Ok(mut m) = self.slot_block_time.lock() { m.insert(b.slot, bt); } }
            }
            ReplicaBlockInfoVersions::V0_0_3(b) => {
                if let Some(bt) = b.block_time { if let Ok(mut m) = self.slot_block_time.lock() { m.insert(b.slot, bt); } }
            }
            ReplicaBlockInfoVersions::V0_0_4(b) => {
                if let Some(bt) = b.block_time { if let Ok(mut m) = self.slot_block_time.lock() { m.insert(b.slot, bt); } }
            }
        }
        Ok(())
    }

    fn on_unload(&mut self) {
        self.file_log("on_unload");
    }

    fn account_data_notifications_enabled(&self) -> bool { false }
    fn account_data_snapshot_notifications_enabled(&self) -> bool { false }
    fn transaction_notifications_enabled(&self) -> bool { true }
    fn entry_notifications_enabled(&self) -> bool { false }
}

// Export plugin
#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub unsafe extern "C" fn _create_plugin() -> *mut dyn GeyserPlugin {
    Box::into_raw(Box::new(PumpFunSqlitePlugin::new()))
}
