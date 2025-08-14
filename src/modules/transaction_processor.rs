// Обработка транзакций Pump.fun

use crate::modules::constants::*;
use solana_message::VersionedMessage;
use pumpfun::instructions::{Create, Buy, Sell};
use pumpfun::common::stream::{parse_event, PumpFunEvent, CreateEvent, TradeEvent, CompleteEvent};
use borsh::BorshDeserialize;

#[derive(Debug)]
pub struct TransactionProcessor;

impl TransactionProcessor {
    pub fn new() -> Self {
        Self
    }

    // Извлечение всех инструкций Pump.fun из транзакции
    pub fn extract_pumpfun_instructions(&self, message: &VersionedMessage) -> Vec<(Vec<u8>, Option<String>)> {
        let mut instructions = Vec::new();
        
        match message {
            VersionedMessage::Legacy(msg) => {
                let keys = &msg.account_keys;
                for ix in msg.instructions.iter() {
                    if self.is_pumpfun_instruction(&ix.data) {
                        let mint = self.extract_mint_from_instruction(&ix.data, &ix.accounts, keys);
                        instructions.push((ix.data.clone(), mint));
                    }
                }
            }
            VersionedMessage::V0(msg) => {
                let keys = &msg.account_keys;
                for ix in msg.instructions.iter() {
                    if self.is_pumpfun_instruction(&ix.data) {
                        let mint = self.extract_mint_from_instruction(&ix.data, &ix.accounts, keys);
                        instructions.push((ix.data.clone(), mint));
                    }
                }
            }
        }
        
        instructions
    }

    // Проверка, является ли инструкция Pump.fun
    fn is_pumpfun_instruction(&self, data: &[u8]) -> bool {
        if data.len() >= 8 {
            let disc = &data[0..8];
            if disc == DISC_BUY || disc == DISC_SELL || disc == DISC_CREATE {
                return true;
            }
            
            // Поиск дискриминатора внутри данных
            for pos in 0..=data.len().saturating_sub(8) {
                let d = &data[pos..pos + 8];
                if d == DISC_BUY || d == DISC_SELL || d == DISC_CREATE {
                    return true;
                }
            }
        }
        false
    }

    // Извлечение mint из инструкции
    fn extract_mint_from_instruction(&self, data: &[u8], accounts: &[u8], keys: &[agave_geyser_plugin_interface::solana_sdk::pubkey::Pubkey]) -> Option<String> {
        if data.len() >= 8 {
            let disc = &data[0..8];
            if disc == DISC_CREATE {
                // Для CREATE mint в позиции 0
                accounts.get(0).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
            } else if disc == DISC_BUY || disc == DISC_SELL {
                // Для BUY/SELL mint в позиции 2
                accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
            } else {
                // Fallback на позицию 2
                accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
            }
        } else {
            accounts.get(2).and_then(|&i| keys.get(i as usize)).map(|k| k.to_string())
        }
    }

    // Обработка одной инструкции используя библиотеку pumpfun-rs
    pub fn process_instruction(&self, data: &[u8], mint: &str) -> Option<InstructionInfo> {
        if data.len() < 8 {
            return None;
        }

        let disc = &data[0..8];
        let instruction_data = &data[8..];

        if disc == Create::DISCRIMINATOR {
            match Create::try_from_slice(instruction_data) {
                Ok(create_ix) => Some(InstructionInfo::Create {
                    mint: mint.to_string(),
                    name: create_ix.name,
                    symbol: create_ix.symbol,
                    uri: create_ix.uri,
                }),
                Err(_) => None,
            }
        } else if disc == Buy::DISCRIMINATOR {
            match Buy::try_from_slice(instruction_data) {
                Ok(buy_ix) => Some(InstructionInfo::Buy {
                    mint: mint.to_string(),
                    token_amount: buy_ix.amount,
                    sol_amount: buy_ix.max_sol_cost,
                }),
                Err(_) => None,
            }
        } else if disc == Sell::DISCRIMINATOR {
            match Sell::try_from_slice(instruction_data) {
                Ok(sell_ix) => Some(InstructionInfo::Sell {
                    mint: mint.to_string(),
                    token_amount: sell_ix.amount,
                    sol_amount: sell_ix.min_sol_output,
                }),
                Err(_) => None,
            }
        } else {
            None
        }
    }

    // Парсинг событий из логов транзакций
    pub fn parse_events_from_logs(&self, signature: &str, logs: &[String]) -> Vec<PumpFunEvent> {
        let mut events = Vec::new();
        
        for log in logs {
            // Ищем Program data в логах
            if let Some(data_start) = log.find("Program data: ") {
                let data = &log[data_start + 14..];
                if let Ok(event) = parse_event(signature, data) {
                    events.push(event);
                }
            }
        }
        
        events
    }
}

#[derive(Debug, Clone)]
pub enum InstructionInfo {
    Create {
        mint: String,
        name: String,
        symbol: String,
        uri: String,
    },
    Buy {
        mint: String,
        token_amount: u64,
        sol_amount: u64,
    },
    Sell {
        mint: String,
        token_amount: u64,
        sol_amount: u64,
    },
}
