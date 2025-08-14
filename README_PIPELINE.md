# 🚀 Pump.fun Test Pipeline

Автоматизированный pipeline для тестирования Pump.fun плагина с генерацией случайных параметров.

## 📋 Описание

Pipeline автоматически выполняет следующие шаги:

1. **🧹 Автоматическая очистка БД** - создает резервную копию и очищает базу данных перед каждым тестом
2. **🎲 Генерация случайной конфигурации** - создает JSON файл с случайными параметрами токена
3. **🔄 Запуск тестов** - выполняет `rebuild-run-test.sh` с новой конфигурацией
4. **🔍 Детальная проверка результатов** - сравнивает конфигурацию с результатами в базе данных
5. **📊 Экспорт результатов** - выгружает базу данных в CSV и создает подробные отчеты

## 🛠️ Требования

### Системные зависимости
```bash
# Установка необходимых инструментов
brew install bc      # для математических вычислений
brew install jq      # для работы с JSON
brew install sqlite3 # для работы с базой данных
```

### Структура проекта
```
geyser_plugin_pumpfun/
├── bin/
│   ├── test-pipeline.sh          # Полный pipeline
│   ├── quick-test-pipeline.sh    # Быстрый pipeline
│   └── rebuild-run-test.sh       # Основной тестовый скрипт
├── config/
│   └── geyser.json               # Конфигурация плагина
└── README_PIPELINE.md            # Этот файл
```

## 🚀 Использование

### Быстрый запуск (рекомендуется)
```bash
cd /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun
./bin/quick-test-pipeline.sh
```

### Полный pipeline
```bash
cd /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun
./bin/test-pipeline.sh
```

## 🧹 Автоматическая очистка базы данных

### Что происходит при очистке:
1. **Создание резервной копии** - старая БД сохраняется с временной меткой
2. **Очистка** - удаление старой БД для чистого тестирования
3. **Логирование** - подробная информация о процессе очистки

### Преимущества:
- ✅ **Чистое тестирование** - каждый тест начинается с пустой БД
- ✅ **Сохранение истории** - резервные копии позволяют анализировать предыдущие тесты
- ✅ **Изоляция тестов** - исключение влияния предыдущих тестов на текущий

## 🔍 Детальная проверка результатов

### Проверяемые параметры:

#### 📋 Ожидаемая конфигурация:
- **Имя токена** - название из конфигурации
- **Символ** - символ токена
- **Количество покупки** - SOL для покупки
- **Количество airdrop** - SOL для airdrop
- **Описание** - описание токена

#### 📊 Результаты в базе данных:
- **Имя токена** - фактическое имя в БД
- **Символ** - фактический символ в БД
- **Слот** - номер слота создания
- **Создатель** - адрес создателя токена
- **Gas** - использованный gas

#### 📈 Статистика торговых операций:
- **Всего операций** - общее количество
- **Покупки (buy)** - количество покупок
- **Продажи (sell)** - количество продаж

### Результаты проверки:
- 🎉 **Полное совпадение** - все параметры совпадают
- ⚠️ **Частичное совпадение** - некоторые параметры не совпадают
- ❌ **Нет совпадений** - токен не найден в БД

## 📝 Генерируемые параметры

### Случайные имена токенов
- MoonDoge, SafeMoon, PepeCoin, ShibaInu, DogeElon, BabyDoge
- FlokiInu, Saitama, Bonfire, Hoge, CumRocket, SafeMars
- MoonRat, PigToken, RocketMoon, MoonPirate, SafeGalaxy

### Случайные символы
- MOON, DOGE, PEPE, SHIB, SAFE, BABY, FLOKI, SAITA
- BONF, HOGE, CUM, MARS, RAT, PIG, ROCK, PIRATE
- GALX, TOKEN, STAR, PUMP, RISE, EARN, SWAP, TRADE

### Случайные описания
- "The next big thing in crypto! 🚀"
- "Safe and secure token with amazing potential! 💎"
- "Community driven token with strong fundamentals! 🏆"
- "Innovative DeFi token with unique features! ⚡"

### Случайные значения
- **Airdrop:** 5.0 - 20.0 SOL
- **Покупка:** 0.1 - 5.0 SOL
- **Priority Fee:** 300k-800k units, 100M-300M price
- **Таймаут:** 20-50 секунд

## 📊 Результаты

После выполнения pipeline создаются следующие файлы:

### Конфигурация
- `test_config_YYYYMMDD_HHMMSS.json` - сгенерированная конфигурация

### CSV экспорт
- `trades_YYYYMMDD_HHMMSS.csv` - торговые операции
- `mints_YYYYMMDD_HHMMSS.csv` - созданные токены

### Резервные копии БД
- `pumpfun.db.backup.YYYYMMDD_HHMMSS` - резервные копии базы данных

### Отчет (только в полном pipeline)
- `report.txt` - детальный отчет о тестировании

## 🔍 Проверка результатов

### Автоматическая проверка
Pipeline автоматически проверяет:
- ✅ Совпадение имени и символа токена
- ✅ Количество торговых операций
- ✅ Количество созданных токенов
- ✅ Корректность операций buy/sell
- ✅ Детальную статистику по операциям

### Ручная проверка
```bash
# Просмотр последней конфигурации
cat test_config_*.json | tail -1

# Просмотр статистики БД
sqlite3 /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db "SELECT COUNT(*) as trades FROM trades; SELECT COUNT(*) as mints FROM mints;"

# Просмотр последних токенов
sqlite3 /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db "SELECT name, symbol, slot FROM mints ORDER BY slot DESC LIMIT 5;"

# Просмотр резервных копий
ls -la /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db.backup.*
```

## 📝 Получение отчета о проверках

### 🚀 **Автоматическое создание отчета**

Pipeline **автоматически создает подробный отчет** о проверках в файле `verification_report_YYYYMMDD_HHMMSS.txt`.

#### **Что содержится в отчете:**

##### 📋 **Конфигурация:**
- Имя токена
- Символ токена  
- Количество покупки (SOL)
- Количество airdrop (SOL)
- Описание токена

##### 📊 **Результаты в базе данных:**
- Информация о найденном токене
- Слот создания
- Создатель токена
- Использованный gas

##### 📈 **Статистика торговых операций:**
- Общее количество операций
- Количество покупок (buy)
- Количество продаж (sell)

##### 🔍 **Последние торговые операции:**
- Детальная таблица последних 5 операций
- Слот, направление, токен, количества

##### 🔍 **Сравнение конфигурации с результатами:**
- ✅ **Полное совпадение** - все параметры совпадают
- ⚠️ **Частичное совпадение** - некоторые параметры не совпадают
- ❌ **Нет совпадений** - токен не найден в БД

##### 📁 **Созданные файлы:**
- Путь к конфигурации
- Путь к базе данных
- CSV экспорт

##### ⏱️ **Время выполнения:**
- Время начала и завершения проверки

### 📍 **Где найти отчеты**

#### **Автоматически созданные файлы:**
```bash
# Отчеты о проверках
verification_report_20250813_152243.txt
verification_report_20250813_151544.txt
verification_report_20250813_150935.txt

# Конфигурации
test_config_20250813_152124.json
test_config_20250813_151424.json
test_config_20250813_150819.json

# CSV экспорт
trades_20250813_152243.csv
mints_20250813_152243.csv
trades_20250813_151544.csv
mints_20250813_151544.csv
```

#### **Просмотр всех отчетов:**
```bash
# Список всех отчетов
ls -la verification_report_*.txt

# Список всех конфигураций
ls -la test_config_*.json

# Список всех CSV файлов
ls -la trades_*.csv mints_*.csv
```

### 🔍 **Ручной анализ результатов**

#### **Просмотр конкретного отчета:**
```bash
# Чтение отчета
cat verification_report_20250813_152243.txt

# Просмотр в редакторе
nano verification_report_20250813_152243.txt
# или
code verification_report_20250813_152243.txt
```

#### **Анализ конфигурации:**
```bash
# Просмотр конфигурации
cat test_config_20250813_152124.json

# Краткая информация о токене
jq '.token_metadata.name, .token_metadata.symbol, .buy_amount_sol' test_config_20250813_152124.json
```

#### **Анализ CSV данных:**
```bash
# Просмотр торговых операций
head -5 trades_20250813_152243.csv

# Просмотр созданных токенов
cat mints_20250813_152243.csv

# Подсчет операций
wc -l trades_20250813_152243.csv mints_20250813_152243.csv
```

### 📊 **Сравнение нескольких тестов**

#### **Анализ всех конфигураций:**
```bash
# Сравнение имен токенов
for f in test_config_*.json; do
    echo "=== $f ==="
    jq -r '.token_metadata.name, .token_metadata.symbol, .buy_amount_sol' "$f"
    echo ""
done
```

#### **Анализ всех отчетов:**
```bash
# Поиск успешных тестов
grep -l "ПОЛНОЕ СОВПАДЕНИЕ" verification_report_*.txt

# Поиск проблемных тестов
grep -l "ЧАСТИЧНОЕ СОВПАДЕНИЕ" verification_report_*.txt

# Статистика по всем тестам
echo "=== СТАТИСТИКА ПО ВСЕМ ТЕСТАМ ==="
echo "Всего отчетов: $(ls verification_report_*.txt | wc -l)"
echo "Полных совпадений: $(grep -l "ПОЛНОЕ СОВПАДЕНИЕ" verification_report_*.txt | wc -l)"
echo "Частичных совпадений: $(grep -l "ЧАСТИЧНОЕ СОВПАДЕНИЕ" verification_report_*.txt | wc -l)"
```

### 🎯 **Примеры использования отчетов**

#### **Быстрая проверка результатов:**
```bash
# Последний отчет
latest_report=$(ls -t verification_report_*.txt | head -1)
echo "Последний отчет: $latest_report"
cat "$latest_report"
```

#### **Поиск конкретного токена:**
```bash
# Поиск по имени
grep -l "SafeMoon" verification_report_*.txt

# Поиск по символу
grep -l "MOON" verification_report_*.txt
```

#### **Анализ производительности:**
```bash
# Время выполнения тестов
for f in verification_report_*.txt; do
    echo "=== $f ==="
    grep "Время проверки\|Проверка завершена" "$f"
    echo ""
done
```

### 🔧 **Настройка отчетов**

#### **Изменение формата отчета:**
Отредактируйте функцию `save_verification_report()` в скриптах:

```bash
# В quick-test-pipeline.sh или test-pipeline.sh
save_verification_report() {
    # Добавьте новые поля
    echo "Новое поле: значение"
    
    # Измените формат
    echo "=== НОВЫЙ ЗАГОЛОВОК ==="
}
```

#### **Добавление новых проверок:**
```bash
# Добавьте новые SQL запросы
local new_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM new_table;" 2>/dev/null || echo "0")
echo "Новая статистика: $new_count"
```

### 📈 **Мониторинг и алерты**

#### **Автоматические уведомления:**
```bash
# Проверка успешности тестов
if grep -q "ПОЛНОЕ СОВПАДЕНИЕ" "$report_file"; then
    echo "✅ Тест прошел успешно: $report_file"
else
    echo "❌ Тест не прошел: $report_file"
    # Отправка уведомления
    # mail -s "Test Failed" admin@example.com < "$report_file"
fi
```

#### **Создание сводного отчета:**
```bash
# Создание сводки по всем тестам
{
    echo "=== СВОДНЫЙ ОТЧЕТ ПО ВСЕМ ТЕСТАМ ==="
    echo "Дата: $(date)"
    echo ""
    
    for f in verification_report_*.txt; do
        echo "=== $(basename "$f") ==="
        grep -E "(Имя:|Символ:|ПОЛНОЕ СОВПАДЕНИЕ|ЧАСТИЧНОЕ СОВПАДЕНИЕ)" "$f"
        echo ""
    done
} > summary_report_$(date +%Y%m%d_%H%M%S).txt
```

## ⚙️ Настройка

### Изменение диапазонов генерации
Отредактируйте функции в скрипте:

```bash
# В quick-test-pipeline.sh
generate_test_config() {
    # Измените массивы names, symbols, descriptions
    # Измените диапазоны buy_amount и airdrop_amount
}
```

### Добавление новых параметров
```bash
# Добавьте новые функции генерации
generate_random_new_param() {
    local values=("value1" "value2" "value3")
    echo "${values[$RANDOM % ${#values[@]}]}"
}

# Используйте в generate_test_config
local new_param=$(generate_random_new_param)
```

### Настройка очистки БД
```bash
# В функции clean_database()
clean_database() {
    local db_path="/path/to/your/database.db"
    # Настройте путь к вашей БД
}
```

## 🐛 Устранение неполадок

### Ошибка "bc не установлен"
```bash
brew install bc
```

### Ошибка "jq не установлен"
```bash
brew install jq
```

### Ошибка "sqlite3 не установлен"
```bash
brew install sqlite3
```

### Ошибка "База данных не найдена"
- Убедитесь, что `rebuild-run-test.sh` выполнился успешно
- Проверьте путь к базе данных: `/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db`

### Ошибка "Конфигурация не скопирована"
- Проверьте права доступа к директории pumpfun-rs
- Убедитесь, что путь корректный

### Проблемы с очисткой БД
- Проверьте права доступа к файлу БД
- Убедитесь, что БД не заблокирована другими процессами
- Проверьте свободное место на диске для резервных копий

## 📈 Мониторинг

### Логи выполнения
Pipeline выводит цветные логи:
- 🔵 **INFO** - информационные сообщения
- 🟢 **SUCCESS** - успешные операции
- 🟡 **WARNING** - предупреждения
- 🔴 **ERROR** - ошибки

### Статистика выполнения
- Время очистки БД
- Время генерации конфигурации
- Время выполнения тестов
- Количество созданных токенов
- Количество торговых операций
- Детали совпадений/несовпадений

## 🔄 Автоматизация

### Cron job для регулярного тестирования
```bash
# Добавьте в crontab для ежедневного тестирования в 2:00
0 2 * * * /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun/bin/quick-test-pipeline.sh >> /var/log/pumpfun-test.log 2>&1
```

### CI/CD интеграция
Pipeline можно интегрировать в GitHub Actions или другие CI/CD системы:

```yaml
# .github/workflows/test-pipeline.yml
name: Pump.fun Test Pipeline
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Install dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y bc jq sqlite3
      - name: Run Test Pipeline
        run: ./bin/quick-test-pipeline.sh
```

## 📚 Примеры использования

### Тестирование одного токена
```bash
./bin/quick-test-pipeline.sh
```

### Множественное тестирование
```bash
for i in {1..5}; do
    echo "Тест $i из 5"
    ./bin/quick-test-pipeline.sh
    sleep 10
done
```

### Тестирование с логированием
```bash
./bin/quick-test-pipeline.sh 2>&1 | tee test_run_$(date +%Y%m%d_%H%M%S).log
```

### Анализ резервных копий
```bash
# Список всех резервных копий
ls -la /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db.backup.*

# Анализ конкретной резервной копии
sqlite3 /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db.backup.20250813_151424 "SELECT * FROM mints;"
```

## 🤝 Вклад в проект

### Добавление новых токенов
1. Отредактируйте массивы в функциях генерации
2. Добавьте соответствующие символы
3. Протестируйте pipeline

### Улучшение проверок
1. Добавьте новые функции верификации
2. Расширьте экспорт данных
3. Улучшите отчетность

### Улучшение очистки БД
1. Добавьте дополнительные проверки перед очисткой
2. Реализуйте сжатие резервных копий
3. Добавьте автоматическую очистку старых резервных копий

## 📞 Поддержка

При возникновении проблем:
1. Проверьте логи выполнения
2. Убедитесь в корректности путей
3. Проверьте наличие всех зависимостей
4. Проверьте права доступа к файлам БД
5. Создайте issue в репозитории проекта

---

**🎯 Цель:** Автоматизированное тестирование Pump.fun плагина с максимальным покрытием сценариев использования, включая автоматическую очистку БД и детальную проверку результатов.
