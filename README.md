# 🚀 Pump.fun Geyser Plugin

Geyser плагин для отслеживания событий Pump.fun в Solana с сохранением в SQLite базу данных.

## 📋 Описание

Плагин автоматически отслеживает все транзакции Pump.fun и сохраняет их в две таблицы:
- **`trades`** - торговые операции (buy/sell)
- **`mints`** - созданные токены

## 🛠️ Установка и настройка

### Зависимости
```bash
# Установка необходимых инструментов
brew install bc      # для математических вычислений
brew install jq      # для работы с JSON
brew install sqlite3 # для работы с базой данных
```

### Сборка
```bash
cargo build --release
```

## 🚀 Использование

### Автоматизированное тестирование (рекомендуется)

#### Быстрый pipeline
```bash
cd /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun
./bin/quick-test-pipeline.sh
```

#### Полный pipeline
```bash
cd /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun
./bin/test-pipeline.sh
```

### Ручное тестирование
```bash
# Запуск тестового валидатора и плагина
./bin/rebuild-run-test.sh
```

## 📊 Структура базы данных

### Таблица `trades`
| Поле | Тип | Описание |
|------|-----|----------|
| `slot` | INTEGER | Номер слота Solana |
| `block_time` | INTEGER | Время блока |
| `tx_idx` | INTEGER | Индекс транзакции в слоте |
| `signing_wallet` | TEXT | Кошелек подписанта |
| `direction` | TEXT | Направление (buy/sell) |
| `base_coin` | TEXT | Адрес токена |
| `base_coin_amount` | INTEGER | Количество токенов |
| `quote_coin_amount` | INTEGER | Количество SOL |
| `virtual_token_balance_after` | INTEGER | Виртуальный баланс токенов |
| `virtual_sol_balance_after` | INTEGER | Виртуальный баланс SOL |

### Таблица `mints`
| Поле | Тип | Описание |
|------|-----|----------|
| `token_mint_address` | TEXT | Адрес токена (PRIMARY KEY) |
| `block_time` | INTEGER | Время блока |
| `slot` | INTEGER | Номер слота |
| `tx_idx` | INTEGER | Индекс транзакции |
| `creator` | TEXT | Создатель токена |
| `bundle_size` | INTEGER | Размер бандла |
| `gas_used` | INTEGER | Использованный gas |
| `name` | TEXT | Название токена |
| `symbol` | TEXT | Символ токена |
| `url` | TEXT | URL метаданных |

## 🔍 Анализ данных

### Статистика
```bash
# Количество записей
sqlite3 pumpfun.db "SELECT COUNT(*) as trades FROM trades; SELECT COUNT(*) as mints FROM mints;"

# Последние операции
sqlite3 pumpfun.db "SELECT slot, direction, base_coin FROM trades ORDER BY slot DESC LIMIT 10;"

# Последние токены
sqlite3 pumpfun.db "SELECT slot, name, symbol FROM mints ORDER BY slot DESC LIMIT 5;"
```

### Экспорт в CSV
```bash
# Экспорт trades
sqlite3 pumpfun.db ".mode csv" ".headers on" "SELECT * FROM trades ORDER BY slot;" > trades.csv

# Экспорт mints
sqlite3 pumpfun.db ".mode csv" ".headers on" "SELECT * FROM mints ORDER BY slot;" > mints.csv
```

## ⚙️ Конфигурация

### Файл конфигурации плагина
```json
{
  "log_path": "pumpfun-plugin.log",
  "db_path": "pumpfun.db",
  "idl_root": "/path/to/pumpfun-rs"
}
```

### Файл конфигурации тестов
```json
{
  "rpc_url": "http://localhost:8899",
  "airdrop_amount_sol": 10.0,
  "token_metadata": {
    "name": "Test Token",
    "symbol": "TEST",
    "description": "Test token description",
    "file": "./image.png",
    "twitter": "@TestToken",
    "telegram": "https://t.me/TestToken",
    "website": "https://testtoken.com"
  },
  "priority_fee": {
    "unit_limit": 400000,
    "unit_price": 150000000
  },
  "buy_amount_sol": 1.0,
  "wait_timeout_seconds": 30
}
```

## 🎯 Pipeline для автоматизированного тестирования

### Что делает pipeline:
1. **🧹 Автоматическая очистка БД** - создает резервную копию и очищает базу данных перед каждым тестом
2. **🎲 Генерирует случайную конфигурацию** с разными параметрами токена
3. **🔄 Запускает тесты** с новой конфигурацией
4. **🔍 Детально проверяет результаты** - сравнивает конфигурацию с результатами в БД
5. **📊 Экспортирует результаты** в CSV и создает подробные отчеты

### Генерируемые параметры:
- **Имена токенов:** MoonDoge, SafeMoon, PepeCoin, ShibaInu, DogeElon, BabyDoge
- **Символы:** MOON, DOGE, PEPE, SHIB, SAFE, BABY, FLOKI, SAITA
- **Описания:** Случайные описания с эмодзи
- **Количества:** Airdrop 5-20 SOL, покупка 0.1-5.0 SOL
- **Priority Fee:** 300k-800k units, 100M-300M price
- **Таймауты:** 20-50 секунд

### Результаты pipeline:
- `test_config_YYYYMMDD_HHMMSS.json` - сгенерированная конфигурация
- `trades_YYYYMMDD_HHMMSS.csv` - торговые операции
- `mints_YYYYMMDD_HHMMSS.csv` - созданные токены
- `pumpfun.db.backup.YYYYMMDD_HHMMSS` - резервные копии базы данных

### Преимущества автоматической очистки:
- ✅ **Чистое тестирование** - каждый тест начинается с пустой БД
- ✅ **Сохранение истории** - резервные копии позволяют анализировать предыдущие тесты
- ✅ **Изоляция тестов** - исключение влияния предыдущих тестов на текущий

### Детальная проверка результатов:
- 🎉 **Полное совпадение** - все параметры совпадают
- ⚠️ **Частичное совпадение** - некоторые параметры не совпадают
- ❌ **Нет совпадений** - токен не найден в БД

### 📝 **Автоматические отчеты о проверках**

Pipeline **автоматически создает подробный отчет** в файле `verification_report_YYYYMMDD_HHMMSS.txt`:

#### **Содержимое отчета:**
- 📋 **Конфигурация** - параметры токена, покупки, airdrop
- 📊 **Результаты в БД** - информация о созданном токене
- 📈 **Статистика операций** - количество buy/sell операций
- 🔍 **Последние операции** - детальная таблица операций
- 🔍 **Сравнение** - совпадение конфигурации с результатами
- 📁 **Созданные файлы** - пути к конфигурации, БД, CSV
- ⏱️ **Время выполнения** - начало и завершение проверки

#### **Где найти отчеты:**
```bash
# Автоматически созданные файлы
verification_report_20250813_152243.txt  # Отчет о проверке
test_config_20250813_152124.json         # Конфигурация
trades_20250813_152243.csv               # Торговые операции
mints_20250813_152243.csv                # Созданные токены

# Просмотр отчета
cat verification_report_*.txt | tail -1   # Последний отчет
```

## 🔄 Автоматизация

### Cron job для регулярного тестирования
```bash
# Ежедневное тестирование в 2:00
0 2 * * * /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun/bin/quick-test-pipeline.sh >> /var/log/pumpfun-test.log 2>&1
```

### Множественное тестирование
```bash
for i in {1..5}; do
    echo "Тест $i из 5"
    ./bin/quick-test-pipeline.sh
    sleep 10
done
```

## 🐛 Устранение неполадок

### Ошибка "База данных не найдена"
- Убедитесь, что `rebuild-run-test.sh` выполнился успешно
- Проверьте путь: `/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db`

### Ошибка "Конфигурация не скопирована"
- Проверьте права доступа к директории pumpfun-rs
- Убедитесь в корректности путей

### Ошибки зависимостей
```bash
brew install bc      # для математических вычислений
brew install jq      # для работы с JSON
brew install sqlite3 # для работы с базой данных
```

## 📚 Документация

- [README_PIPELINE.md](README_PIPELINE.md) - Подробная документация по pipeline
- [README_TEST.md](../pumpfun-rs/README_TEST.md) - Документация по тестированию

## 🤝 Вклад в проект

### Добавление новых токенов
1. Отредактируйте массивы в функциях генерации
2. Добавьте соответствующие символы
3. Протестируйте pipeline

### Улучшение проверок
1. Добавьте новые функции верификации
2. Расширьте экспорт данных
3. Улучшите отчетность

## 📞 Поддержка

При возникновении проблем:
1. Проверьте логи выполнения
2. Убедитесь в корректности путей
3. Проверьте наличие всех зависимостей
4. Создайте issue в репозитории проекта

---

**🎯 Цель:** Автоматизированное отслеживание и тестирование Pump.fun событий с максимальным покрытием сценариев использования.
