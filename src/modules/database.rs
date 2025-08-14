// Работа с базой данных SQLite

use rusqlite::Connection;
use crate::modules::constants::*;
use crate::modules::transaction_processor::InstructionInfo;

#[derive(Debug)]
pub struct DatabaseManager;

impl DatabaseManager {
    pub fn new() -> Self {
        Self
    }

    // Инициализация схемы БД
    pub fn initialize_schema(&self, conn: &Connection) -> Result<(), rusqlite::Error> {
        // Таблица для минтов
        conn.execute(
            "CREATE TABLE IF NOT EXISTS mints (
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
            )",
            [],
        )?;

        // Таблица для торгов
        conn.execute(
            "CREATE TABLE IF NOT EXISTS trades (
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
            )",
            [],
        )?;

        Ok(())
    }

    // Вставка минта
    pub fn insert_mint(&self, conn: &Connection, info: &InstructionInfo, slot: i64, tx_idx: i64, 
                      block_time: i64, creator: &str, signature: &str) -> Result<(), rusqlite::Error> {
        if let InstructionInfo::Create { mint, name, symbol, uri } = info {
            conn.execute(
                "INSERT OR IGNORE INTO mints (
                    token_mint_address, block_time, slot, tx_idx, creator,
                    bundle_size, gas_used, name, symbol, url, decimals, init_tx
                ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                rusqlite::params![
                    mint, block_time, slot, tx_idx, creator,
                    1, 0, name, symbol, uri, 6, signature
                ],
            )?;
        }
        Ok(())
    }

    // Вставка торга
    pub fn insert_trade(&self, conn: &Connection, info: &InstructionInfo, slot: i64, tx_idx: i64,
                       block_time: i64, signer: &str) -> Result<(), rusqlite::Error> {
        match info {
            InstructionInfo::Buy { mint, token_amount, sol_amount } => {
                conn.execute(
                    "INSERT INTO trades (
                        slot, block_time, tx_idx, signing_wallet, direction,
                        base_coin, base_coin_amount, quote_coin_amount,
                        virtual_token_balance_after, virtual_sol_balance_after
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                    rusqlite::params![
                        slot, block_time, tx_idx, signer, "buy",
                        mint, *token_amount as i64, *sol_amount as i64, 0, 0
                    ],
                )?;
            }
            InstructionInfo::Sell { mint, token_amount, sol_amount } => {
                conn.execute(
                    "INSERT INTO trades (
                        slot, block_time, tx_idx, signing_wallet, direction,
                        base_coin, base_coin_amount, quote_coin_amount,
                        virtual_token_balance_after, virtual_sol_balance_after
                    ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                    rusqlite::params![
                        slot, block_time, tx_idx, signer, "sell",
                        mint, *token_amount as i64, *sol_amount as i64, 0, 0
                    ],
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    // Расчет виртуального SOL баланса
    pub fn calculate_virtual_sol_balance(&self, conn: &Connection, mint: &str, new_sol_amount: u64) -> u64 {
        let total_bought: i64 = conn
            .prepare("SELECT COALESCE(SUM(quote_coin_amount), 0) FROM trades WHERE base_coin = ? AND direction = 'buy'")
            .and_then(|mut stmt| {
                stmt.query_row(rusqlite::params![mint], |row| row.get(0))
            })
            .unwrap_or(0);

        BASE_VIRTUAL_SOL + total_bought as u64 + new_sol_amount
    }

    // Проверка градуации
    pub fn check_graduation(&self, conn: &Connection, mint: &str, virtual_sol_balance: u64, slot: u64) -> bool {
        if virtual_sol_balance >= GRADUATION_THRESHOLD {
            // Проверяем, не градуировал ли уже
            let already_graduated: bool = conn
                .prepare("SELECT has_graduated FROM mints WHERE token_mint_address = ?")
                .and_then(|mut stmt| {
                    stmt.query_row(rusqlite::params![mint], |row| row.get(0))
                })
                .unwrap_or(false);

            if !already_graduated {
                let _ = conn.execute(
                    "UPDATE mints SET has_graduated = TRUE, slot_graduated = ? WHERE token_mint_address = ?",
                    rusqlite::params![slot as i64, mint]
                );
                return true;
            }
        }
        false
    }
}
