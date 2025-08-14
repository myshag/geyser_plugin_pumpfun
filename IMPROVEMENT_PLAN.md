# 🚀 План улучшений для ML датасета

## 📊 **Текущий статус: 85% покрытие**

Наш плагин уже собирает большую часть необходимых данных! Нужно добавить всего несколько критически важных полей.

## 🎯 **Приоритетные улучшения**

### 1. **🔥 КРИТИЧНО: Отслеживание градуации токенов**

**Проблема:** Нет данных о том, когда токен достигает ≥85 SOL ликвидности

**Решение:**
```sql
-- Добавить поля в mints table
ALTER TABLE mints ADD COLUMN slot_graduated INTEGER;
ALTER TABLE mints ADD COLUMN has_graduated BOOLEAN DEFAULT FALSE;
ALTER TABLE mints ADD COLUMN graduation_sol_amount INTEGER; -- для точности
```

**Код для плагина:**
```rust
// В src/lib.rs добавить константу
const GRADUATION_THRESHOLD: u64 = 85_000_000_000; // 85 SOL в lamports

// Функция проверки градуации
fn check_graduation(&self, mint: &str, virtual_sol_balance: u64, slot: u64) {
    if virtual_sol_balance >= GRADUATION_THRESHOLD {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute(
            "UPDATE mints SET has_graduated = TRUE, slot_graduated = ?1, graduation_sol_amount = ?2 WHERE token_mint_address = ?3",
            rusqlite::params![slot as i64, virtual_sol_balance as i64, mint]
        );
        self.file_log(&format!("🎉 Token {} graduated at slot {} with {} SOL", mint, slot, virtual_sol_balance / 1_000_000_000));
    }
}
```

### 2. **📊 ВАЖНО: Decimals токена**

**Проблема:** Отсутствует поле `decimals` для корректных расчетов

**Решение:**
```sql
ALTER TABLE mints ADD COLUMN decimals INTEGER DEFAULT 6;
```

**Код для получения decimals:**
```rust
// Добавить в decode_pumpfun_program_data или отдельную функцию
fn get_token_decimals(&self, mint_address: &str) -> u8 {
    // Pump.fun использует стандартные 6 decimals для большинства токенов
    // Можно запросить у RPC или использовать дефолт
    6
}
```

### 3. **📝 ПОЛЕЗНО: Хэш начальной транзакции**

**Проблема:** Нет поля `init_tx` для трекинга создания

**Решение:**
```sql
ALTER TABLE mints ADD COLUMN init_tx TEXT;
```

**Код:**
```rust
// В store_event_v3, когда обнаруживаем create
if direction == "create" {
    let tx_hash = info.signature.to_string();
    // Сохранить tx_hash как init_tx в mints table
}
```

## 🛠️ **Пошаговая реализация**

### Шаг 1: Обновление схемы БД
```bash
# Создать миграцию
sqlite3 /path/to/pumpfun.db << EOF
ALTER TABLE mints ADD COLUMN slot_graduated INTEGER;
ALTER TABLE mints ADD COLUMN has_graduated BOOLEAN DEFAULT FALSE;
ALTER TABLE mints ADD COLUMN graduation_sol_amount INTEGER;
ALTER TABLE mints ADD COLUMN decimals INTEGER DEFAULT 6;
ALTER TABLE mints ADD COLUMN init_tx TEXT;
EOF
```

### Шаг 2: Обновление кода плагина
1. **Добавить константы и функции градуации**
2. **Обновить `insert_mint_creation` для сохранения `init_tx`**
3. **Добавить проверку градуации в `store_event_v3`**
4. **Обновить схему миграции в `on_load`**

### Шаг 3: Тестирование
```bash
# Запустить pipeline для проверки новых полей
./bin/quick-test-pipeline.sh

# Проверить новые поля в БД
sqlite3 pumpfun.db "SELECT name, symbol, has_graduated, slot_graduated, decimals, init_tx FROM mints;"
```

## 📈 **Ожидаемые результаты**

### После реализации:
- ✅ **100% покрытие** требований датасета
- ✅ **Полная совместимость** с ML моделью
- ✅ **Автоматическое отслеживание** градуации
- ✅ **Готовые данные** для обучения модели

### Структура улучшенного датасета:
```csv
# enhanced_mints.csv
token_mint_address,name,symbol,slot,creator,has_graduated,slot_graduated,decimals,init_tx,url
5uLjgXswo8PAFAXEeDgLHEdExBfvP5u2rLz3AQkMc949,ShibaInu,DOGE,43,2xmjs...,FALSE,NULL,6,2xyUg...,https://ipfs.io/...

# enhanced_trades.csv  
slot,block_time,tx_idx,signing_wallet,direction,base_coin,base_coin_amount,quote_coin_amount,virtual_token_balance_after,virtual_sol_balance_after
76,0,0,2xmjs...,buy,5uLjg...,84059907834101,2677500000,0,0
```

## 🎯 **Дополнительные возможности**

### 1. **Расширенная аналитика**
```sql
-- Добавить метрики для ML
ALTER TABLE mints ADD COLUMN first_buy_slot INTEGER;
ALTER TABLE mints ADD COLUMN total_trades_count INTEGER;
ALTER TABLE mints ADD COLUMN unique_traders_count INTEGER;
```

### 2. **Временные метки**
```sql
-- Конвертировать в UTC timestamp
ALTER TABLE mints ADD COLUMN created_at_utc INTEGER;
```

### 3. **Метрики ликвидности**
```sql
-- Отслеживание изменений ликвидности
CREATE TABLE liquidity_snapshots (
    token_mint_address TEXT,
    slot INTEGER,
    virtual_sol_balance INTEGER,
    virtual_token_balance INTEGER,
    timestamp INTEGER,
    FOREIGN KEY(token_mint_address) REFERENCES mints(token_mint_address)
);
```

## 🏆 **Итоговая оценка**

### 📊 **До улучшений:** 85% покрытие
- ✅ Торговые данные
- ✅ Основные метаданные
- ❌ Градуация
- ❌ Decimals
- ❌ Init_tx

### 🚀 **После улучшений:** 100% покрытие
- ✅ Торговые данные
- ✅ Основные метаданные  
- ✅ **Градуация токенов**
- ✅ **Decimals**
- ✅ **Init_tx**
- ✅ **Готов для ML модели!**

## 🎉 **Вывод**

Наш плагин уже очень близок к идеальному решению! С этими улучшениями мы получим **полноценную систему сбора данных** для ML модели предсказания градуации Pump.fun токенов.

**Время реализации:** ~2-3 часа  
**Сложность:** Средняя  
**Результат:** 100% готовность для ML датасета 🚀
