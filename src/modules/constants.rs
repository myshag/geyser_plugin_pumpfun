// Константы для Pump.fun плагина

// Дискриминаторы инструкций Pump.fun
pub const DISC_BUY: [u8; 8] = [102, 6, 61, 18, 1, 218, 235, 234];
pub const DISC_SELL: [u8; 8] = [51, 230, 133, 164, 1, 127, 131, 173];
pub const DISC_CREATE: [u8; 8] = [24, 30, 200, 40, 5, 28, 7, 119];

// Порог градуации (85 SOL в lamports)
pub const GRADUATION_THRESHOLD: u64 = 85_000_000_000;

// Базовый виртуальный SOL баланс (30 SOL в lamports)
pub const BASE_VIRTUAL_SOL: u64 = 30_000_000_000;
