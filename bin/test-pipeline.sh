#!/bin/bash

set -e

# Цвета для вывода
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Функции для логирования
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Функция для генерации случайного имени токена
generate_random_name() {
    local names=(
        "MoonDoge" "SafeMoon" "PepeCoin" "ShibaInu" "DogeElon" 
        "BabyDoge" "FlokiInu" "Saitama" "Bonfire" "Hoge"
        "CumRocket" "SafeMars" "MoonRat" "PigToken" "RocketMoon"
        "MoonPirate" "SafeGalaxy" "MoonToken" "SafeStar" "MoonPump"
        "SafeMoon" "MoonRise" "SafeEarn" "MoonSwap" "SafeTrade"
        "MoonFarm" "SafeStake" "MoonVault" "SafePool" "MoonYield"
        "SafeGarden" "MoonHarvest" "SafeCrop" "MoonSeed" "SafePlant"
    )
    echo "${names[$RANDOM % ${#names[@]}]}"
}

# Функция для генерации случайного символа
generate_random_symbol() {
    local symbols=(
        "MOON" "DOGE" "PEPE" "SHIB" "SAFE" "BABY" "FLOKI" "SAITA"
        "BONF" "HOGE" "CUM" "MARS" "RAT" "PIG" "ROCK" "PIRATE"
        "GALX" "TOKEN" "STAR" "PUMP" "RISE" "EARN" "SWAP" "TRADE"
        "FARM" "STAKE" "VAULT" "POOL" "YIELD" "GARD" "HARV" "CROP"
        "SEED" "PLANT" "GROW" "HARVEST" "FERTILE" "ORGANIC" "NATURAL"
    )
    echo "${symbols[$RANDOM % ${#symbols[@]}]}"
}

# Функция для генерации случайного описания
generate_random_description() {
    local descriptions=(
        "The next big thing in crypto! 🚀"
        "Safe and secure token with amazing potential! 💎"
        "Community driven token with strong fundamentals! 🏆"
        "Innovative DeFi token with unique features! ⚡"
        "The future of decentralized finance! 🌟"
        "Join the revolution! This token will change everything! 🔥"
        "Built for the community, by the community! 🤝"
        "Sustainable tokenomics with long-term vision! 📈"
        "Transparent and fair token distribution! ✨"
        "Leading the way in the new crypto economy! 🎯"
    )
    echo "${descriptions[$RANDOM % ${#descriptions[@]}]}"
}

# Функция для генерации случайного URL
generate_random_url() {
    local domains=(
        "https://example.com" "https://test.com" "https://demo.com"
        "https://sample.com" "https://mock.com" "https://fake.com"
        "https://placeholder.com" "https://dummy.com" "https://temporary.com"
    )
    local paths=(
        "/token" "/coin" "/crypto" "/defi" "/moon" "/safe" "/doge"
        "/pepe" "/shib" "/floki" "/bonfire" "/hoge" "/moonrat"
    )
    echo "${domains[$RANDOM % ${#domains[@]}]}${paths[$RANDOM % ${#paths[@]}]}"
}

# Функция для генерации случайного Twitter аккаунта
generate_random_twitter() {
    local handles=(
        "@MoonDoge" "@SafeMoon" "@PepeCoin" "@ShibaInu" "@DogeElon"
        "@BabyDoge" "@FlokiInu" "@Saitama" "@Bonfire" "@Hoge"
        "@CumRocket" "@SafeMars" "@MoonRat" "@PigToken" "@RocketMoon"
        "@MoonPirate" "@SafeGalaxy" "@MoonToken" "@SafeStar" "@MoonPump"
    )
    echo "${handles[$RANDOM % ${#handles[@]}]}"
}

# Функция для генерации случайного Telegram канала
generate_random_telegram() {
    local channels=(
        "https://t.me/MoonDoge" "https://t.me/SafeMoon" "https://t.me/PepeCoin"
        "https://t.me/ShibaInu" "https://t.me/DogeElon" "https://t.me/BabyDoge"
        "https://t.me/FlokiInu" "https://t.me/Saitama" "https://t.me/Bonfire"
        "https://t.me/Hoge" "https://t.me/CumRocket" "https://t.me/SafeMars"
        "https://t.me/MoonRat" "https://t.me/PigToken" "https://t.me/RocketMoon"
    )
    echo "${channels[$RANDOM % ${#channels[@]}]}"
}

# Функция для генерации случайного файла изображения
generate_random_image() {
    # Всегда используем placeholder, который создается в rebuild-run-test.sh
    echo "./image.png"
}

# Функция для генерации случайного количества SOL для покупки
generate_random_buy_amount() {
    # Генерируем случайное число от 0.1 до 5.0 SOL
    local min=0.1
    local max=5.0
    local range=$(echo "$max - $min" | bc -l)
    local random=$(echo "$RANDOM / 32767.0" | bc -l)
    local result=$(echo "$min + $random * $range" | bc -l)
    printf "%.2f" $result
}

# Функция для генерации случайного airdrop количества
generate_random_airdrop() {
    # Увеличиваем airdrop, чтобы хватило на крупные покупки в тесте
    local min=150.0
    local max=200.0
    local range=$(echo "$max - $min" | bc -l)
    local random=$(echo "$RANDOM / 32767.0" | bc -l)
    local result=$(echo "$min + $random * $range" | bc -l)
    printf "%.1f" $result
}

# Функция для генерации случайных priority fee
generate_random_priority_fee() {
    local unit_limits=(300000 400000 500000 600000 700000 800000)
    local unit_prices=(100000000 150000000 200000000 250000000 300000000)
    
    local unit_limit="${unit_limits[$RANDOM % ${#unit_limits[@]}]}"
    local unit_price="${unit_prices[$RANDOM % ${#unit_prices[@]}]}"
    
    echo "{\"unit_limit\": $unit_limit, \"unit_price\": $unit_price}"
}

# Функция для генерации случайного таймаута
generate_random_timeout() {
    local timeouts=(20 25 30 35 40 45 50)
    echo "${timeouts[$RANDOM % ${#timeouts[@]}]}"
}

# Основная функция генерации конфигурации
generate_random_config() {
    local config_file="$1"
    
    log_info "Генерирую случайную конфигурацию для теста..."
    
    local name=$(generate_random_name)
    local symbol=$(generate_random_symbol)
    local description=$(generate_random_description)
    local file=$(generate_random_image)
    local twitter=$(generate_random_twitter)
    local telegram=$(generate_random_telegram)
    local website=$(generate_random_url)
    local buy_amount=$(generate_random_buy_amount)
    local airdrop_amount=$(generate_random_airdrop)
    local priority_fee=$(generate_random_priority_fee)
    local timeout=$(generate_random_timeout)
    
    # Создаем JSON конфигурацию
    cat > "$config_file" << EOF
{
  "rpc_url": "http://localhost:8899",
  "airdrop_amount_sol": $airdrop_amount,
  "token_metadata": {
    "name": "$name",
    "symbol": "$symbol",
    "description": "$description",
    "file": "$file",
    "twitter": "$twitter",
    "telegram": "$telegram",
    "website": "$website"
  },
  "priority_fee": $priority_fee,
  "buy_amount_sol": $buy_amount,
  "wait_timeout_seconds": $timeout
}
EOF
    
    log_success "Конфигурация сгенерирована: $config_file"
    log_info "Параметры: $name ($symbol) - $buy_amount SOL, timeout: ${timeout}s"
}

# Функция для очистки базы данных
clean_database() {
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    
    log_info "🧹 Очищаю базу данных перед тестом..."
    
    if [ -f "$db_path" ]; then
        # Создаем резервную копию
        local backup_path="${db_path}.backup.$(date +%Y%m%d_%H%M%S)"
        cp "$db_path" "$backup_path"
        log_info "Создана резервная копия: $backup_path"
        
        # Удаляем старую БД
        rm "$db_path"
        log_success "База данных очищена"
    else
        log_info "База данных не найдена, создание новой"
    fi
}

# Функция для сохранения отчета о проверках
save_verification_report() {
    local config_file="$1"
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    # Фиксированное имя отчета
    local report_file="verification_report_20250813_152243.txt"
    
    log_info "📝 Сохраняю отчет о проверках в файл: $report_file"
    
    {
        echo "=== ОТЧЕТ О ПРОВЕРКЕ PUMP.FUN PLUGIN ==="
        echo "Время проверки: $(date)"
        echo "Конфигурация: $config_file"
        echo ""
        
        # Информация о конфигурации
        if [ -f "$config_file" ]; then
            echo "📋 КОНФИГУРАЦИЯ:"
            echo "=================="
            cat "$config_file" | jq -r '. | "Имя: \(.token_metadata.name)"'
            cat "$config_file" | jq -r '. | "Символ: \(.token_metadata.symbol)"'
            cat "$config_file" | jq -r '. | "Покупка: \(.buy_amount_sol) SOL"'
            cat "$config_file" | jq -r '. | "Airdrop: \(.airdrop_amount_sol) SOL"'
            cat "$config_file" | jq -r '. | "Описание: \(.token_metadata.description)"'
            cat "$config_file" | jq -r '. | "Twitter: \(.token_metadata.twitter // "null")"'
            cat "$config_file" | jq -r '. | "Telegram: \(.token_metadata.telegram // "null")"'
            cat "$config_file" | jq -r '. | "Website: \(.token_metadata.website // "null")"'
            cat "$config_file" | jq -r '. | "Priority Fee Limit: \(.priority_fee.unit_limit // "null")"'
            cat "$config_file" | jq -r '. | "Priority Fee Price: \(.priority_fee.unit_price // "null")"'
            cat "$config_file" | jq -r '. | "Timeout: \(.wait_timeout_seconds // "null") сек"'
            echo ""
        fi
        
        # Информация о базе данных
        if [ -f "$db_path" ]; then
            echo "📊 РЕЗУЛЬТАТЫ В БАЗЕ ДАННЫХ:"
            echo "============================="
            
            # Информация о токенах
            local db_name=$(sqlite3 "$db_path" "SELECT name FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            local db_symbol=$(sqlite3 "$db_path" "SELECT symbol FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            local db_slot=$(sqlite3 "$db_path" "SELECT slot FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            local db_creator=$(sqlite3 "$db_path" "SELECT creator FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            local db_gas=$(sqlite3 "$db_path" "SELECT gas_used FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            
            if [ -n "$db_name" ] && [ -n "$db_symbol" ]; then
                echo "✅ Токен найден:"
                echo "   Имя: $db_name"
                echo "   Символ: $db_symbol"
                echo "   Слот: $db_slot"
                echo "   Создатель: $db_creator"
                echo "   Gas: $db_gas"
                echo ""
            else
                echo "❌ Токен не найден в базе данных"
                echo ""
            fi
            
            # Статистика торговых операций
            local trade_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades;" 2>/dev/null || echo "0")
            local buy_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades WHERE direction='buy';" 2>/dev/null || echo "0")
            local sell_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades WHERE direction='sell';" 2>/dev/null || echo "0")
            
            echo "📈 СТАТИСТИКА ТОРГОВЫХ ОПЕРАЦИЙ:"
            echo "================================="
            echo "Всего операций: $trade_count"
            echo "Покупки (buy): $buy_count"
            echo "Продажи (sell): $sell_count"
            echo ""
            
            # Последние операции
            echo "🔍 ПОСЛЕДНИЕ ТОРГОВЫЕ ОПЕРАЦИИ:"
            echo "================================="
            sqlite3 "$db_path" ".mode column" ".headers on" "SELECT slot, direction, base_coin, base_coin_amount, quote_coin_amount FROM trades ORDER BY slot DESC LIMIT 5;" 2>/dev/null || echo "Не удалось получить операции"
            echo ""
            
        else
            echo "❌ База данных не найдена: $db_path"
            echo ""
        fi
        
        # Сравнение конфигурации с результатами
        if [ -f "$config_file" ] && [ -f "$db_path" ]; then
            echo "🔍 СРАВНЕНИЕ КОНФИГУРАЦИИ С РЕЗУЛЬТАТАМИ:"
            echo "==========================================="
            
            local config_name=$(jq -r '.token_metadata.name' "$config_file")
            local config_symbol=$(jq -r '.token_metadata.symbol' "$config_file")
            
            if [ -n "$db_name" ] && [ -n "$db_symbol" ]; then
                local name_match=false
                local symbol_match=false
                
                if [ "$db_name" = "$config_name" ]; then
                    name_match=true
                    echo "✅ Имя токена совпадает: $config_name"
                else
                    echo "⚠️  Имя токена не совпадает: ожидалось '$config_name', получено '$db_name'"
                fi
                
                if [ "$db_symbol" = "$config_symbol" ]; then
                    symbol_match=true
                    echo "✅ Символ токена совпадает: $config_symbol"
                else
                    echo "⚠️  Символ токена не совпадает: ожидалось '$config_symbol', получено '$db_symbol'"
                fi
                
                if [ "$name_match" = true ] && [ "$symbol_match" = true ]; then
                    echo ""
                    echo "🎉 ПОЛНОЕ СОВПАДЕНИЕ! Токен создан корректно."
                else
                    echo ""
                    echo "⚠️  ЧАСТИЧНОЕ СОВПАДЕНИЕ. Проверьте детали выше."
                fi
            else
                echo "❌ Токен не найден в базе данных для сравнения"
            fi
            echo ""
        fi
        
        # Информация о файлах
        echo "📁 СОЗДАННЫЕ ФАЙЛЫ:"
        echo "==================="
        echo "Конфигурация: $config_file"
        echo "База данных: $db_path"
        echo "CSV экспорт: trades_*.csv, mints_*.csv"
        echo ""
        
        # Время выполнения
        echo "⏱️  ВРЕМЯ ВЫПОЛНЕНИЯ:"
        echo "====================="
        echo "Проверка завершена: $(date)"
        echo ""
        
        echo "=== КОНЕЦ ОТЧЕТА ==="
        
    } > "$report_file"
    
    log_success "Отчет сохранен в файл: $report_file"
    echo "$report_file"
}

# Функция для детального сравнения конфигурации с результатами
verify_database_match_detailed() {
    local config_file="$1"
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    
    log_info "🔍 Детальная проверка совпадения конфигурации с результатами..."
    
    if [ ! -f "$db_path" ]; then
        log_error "База данных не найдена: $db_path"
        return 1
    fi
    
    if [ ! -f "$config_file" ]; then
        log_error "Файл конфигурации не найден: $config_file"
        return 1
    fi
    
    # Извлекаем параметры из конфигурации
    local config_name=$(jq -r '.token_metadata.name' "$config_file")
    local config_symbol=$(jq -r '.token_metadata.symbol' "$config_file")
    local config_buy_amount=$(jq -r '.buy_amount_sol' "$config_file")
    local config_airdrop=$(jq -r '.airdrop_amount_sol' "$config_file")
    local config_description=$(jq -r '.token_metadata.description' "$config_file")
    
    log_info "📋 Ожидаемая конфигурация:"
    log_info "   Имя: $config_name"
    log_info "   Символ: $config_symbol"
    log_info "   Покупка: $config_buy_amount SOL"
    log_info "   Airdrop: $config_airdrop SOL"
    log_info "   Описание: $config_description"
    
    # Проверяем таблицу mints
    local db_name=$(sqlite3 "$db_path" "SELECT name FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_symbol=$(sqlite3 "$db_path" "SELECT symbol FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_slot=$(sqlite3 "$db_path" "SELECT slot FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_creator=$(sqlite3 "$db_path" "SELECT creator FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_gas=$(sqlite3 "$db_path" "SELECT gas_used FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    
    if [ -n "$db_name" ] && [ -n "$db_symbol" ]; then
        log_info "📊 Найден токен в БД:"
        log_info "   Имя: $db_name"
        log_info "   Символ: $db_symbol"
        log_info "   Слот: $db_slot"
        log_info "   Создатель: $db_creator"
        log_info "   Gas: $db_gas"
        
        # Проверяем совпадения
        local name_match=false
        local symbol_match=false
        
        if [ "$db_name" = "$config_name" ]; then
            name_match=true
            log_success "✅ Имя токена совпадает: $config_name"
        else
            log_warning "⚠️  Имя токена не совпадает: ожидалось '$config_name', получено '$db_name'"
        fi
        
        if [ "$db_symbol" = "$config_symbol" ]; then
            symbol_match=true
            log_success "✅ Символ токена совпадает: $config_symbol"
        else
            log_warning "⚠️  Символ токена не совпадает: ожидалось '$config_symbol', получено '$db_symbol'"
        fi
        
        if [ "$name_match" = true ] && [ "$symbol_match" = true ]; then
            log_success "🎉 Полное совпадение! Токен создан корректно."
        else
            log_warning "⚠️  Частичное совпадение. Проверьте логи для деталей."
        fi
    else
        log_warning "⚠️  Токен не найден в базе данных"
    fi
    
    # Проверяем таблицу trades
    local trade_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades;" 2>/dev/null || echo "0")
    local buy_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades WHERE direction='buy';" 2>/dev/null || echo "0")
    local sell_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades WHERE direction='sell';" 2>/dev/null || echo "0")
    
    log_info "📈 Статистика торговых операций:"
    log_info "   Всего операций: $trade_count"
    log_info "   Покупки (buy): $buy_count"
    log_info "   Продажи (sell): $sell_count"
    
    # Проверяем, что есть операции buy и sell
    if [ "$buy_count" -gt 0 ] && [ "$sell_count" -gt 0 ]; then
        log_success "✅ Торговые операции корректны: есть покупки и продажи"
    elif [ "$buy_count" -gt 0 ]; then
        log_warning "⚠️  Только покупки: $buy_count операций"
    elif [ "$sell_count" -gt 0 ]; then
        log_warning "⚠️  Только продажи: $sell_count операций"
    else
        log_warning "⚠️  Нет торговых операций"
    fi
    
    # Проверяем последние операции
    log_info "🔍 Последние торговые операции:"
    sqlite3 "$db_path" ".mode column" ".headers on" "SELECT slot, direction, base_coin, base_coin_amount, quote_coin_amount FROM trades ORDER BY slot DESC LIMIT 3;" 2>/dev/null || log_warning "Не удалось получить последние операции"
    
    # Экспортируем БД в CSV
    export_database_to_csv "$db_path"
}

# Функция для экспорта базы данных в CSV
export_database_to_csv() {
    local db_path="$1"
    # Выводим в фиксированные имена
    local csv_dir="."
    
    log_info "Экспортирую базу данных в CSV..."
    
    mkdir -p "$csv_dir"
    
    # Экспорт таблицы trades
    sqlite3 "$db_path" ".mode csv" ".headers on" "SELECT * FROM trades ORDER BY slot;" > "$csv_dir/trades_20250813_150715.csv" 2>/dev/null || log_warning "Не удалось экспортировать trades"
    
    # Экспорт таблицы mints
    sqlite3 "$db_path" ".mode csv" ".headers on" "SELECT * FROM mints ORDER BY slot;" > "$csv_dir/mints.csv" 2>/dev/null || log_warning "Не удалось экспортировать mints"
    
    # Создаем отчет
    cat > "$csv_dir/report.txt" << EOF
Отчет о тестировании Pump.fun плагина
Дата: $(date)
Время: $(date +"%H:%M:%S")

Статистика базы данных:
- Торговые операции (trades): $(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades;" 2>/dev/null || echo "N/A")
- Созданные токены (mints): $(sqlite3 "$db_path" "SELECT COUNT(*) FROM mints;" 2>/dev/null || echo "N/A")

Последние операции:
$(sqlite3 "$db_path" "SELECT slot, direction, base_coin FROM trades ORDER BY slot DESC LIMIT 5;" 2>/dev/null || echo "N/A")

Последние созданные токены:
$(sqlite3 "$db_path" "SELECT slot, name, symbol FROM mints ORDER BY slot DESC LIMIT 3;" 2>/dev/null || echo "N/A")
EOF
    
    log_success "База данных экспортирована в текущую директорию"
    log_info "Файлы: trades_20250813_150715.csv, mints.csv, verification_report_20250813_152243.txt"
}

# Основная функция pipeline
run_test_pipeline() {
    local timestamp=$(date +"%Y%m%d_%H%M%S")
    # Перезаписываем фиксированные имена файлов
    local config_file="test_config_20250813_150502.json"
    
    log_info "🚀 Запуск тестового pipeline для Pump.fun плагина"
    log_info "Время запуска: $(date)"
    
    # Шаг 0: Очистка базы данных
    log_info "🧹 Шаг 0: Очистка базы данных"
    clean_database
    # Удаляем предыдущие результаты (как старые с датой, так и фиксированные имена)
    rm -f test_config_*.json trades_*.csv mints_*.csv verification_report_*.txt 2>/dev/null || true
    rm -rf test_results_* 2>/dev/null || true
    rm -f test_config_20250813_150502.json trades_20250813_150715.csv verification_report_20250813_152243.txt 2>/dev/null || true
    
    # Шаг 1: Генерация случайной конфигурации
    log_info "📝 Шаг 1: Генерация случайной конфигурации"
    generate_random_config "$config_file"
    
    # Шаг 2: Запуск тестового скрипта
    log_info "🔄 Шаг 2: Запуск тестового скрипта"
    log_info "Использую конфигурацию: $config_file"
    
    # Копируем конфигурацию в pumpfun-rs
    cp "$config_file" "/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/config.json"
    
    # Запускаем тестовый скрипт
    log_info "Запускаю rebuild-run-test.sh..."
    if /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun/bin/rebuild-run-test.sh; then
        log_success "✅ Тестовый скрипт выполнен успешно"
    else
        log_error "❌ Ошибка выполнения тестового скрипта"
        return 1
    fi
    
    # Шаг 3: Проверка результатов и экспорт в CSV
    log_info "📊 Шаг 3: Проверка результатов и экспорт в CSV"
    verify_database_match_detailed "$config_file"
    
    # Шаг 4: Создание отчета о проверках (фиксированное имя)
    log_info "📝 Шаг 4: Создание отчета о проверках"
    local report_file=$(save_verification_report "$config_file")

    log_success "🎉 Pipeline завершен успешно!"
    log_info "Результаты сохранены в текущей директории"
    log_info "Конфигурация: test_config_20250813_150502.json"
    log_info "CSV файлы: trades_20250813_150715.csv, mints.csv"
    log_info "Отчет: verification_report_20250813_152243.txt"
}

# Проверка зависимостей
check_dependencies() {
    log_info "Проверяю зависимости..."
    
    # Проверяем наличие bc для вычислений
    if ! command -v bc &> /dev/null; then
        log_error "bc не установлен. Установите: brew install bc"
        exit 1
    fi
    
    # Проверяем наличие jq для работы с JSON
    if ! command -v jq &> /dev/null; then
        log_error "jq не установлен. Установите: brew install jq"
        exit 1
    fi
    
    # Проверяем наличие sqlite3
    if ! command -v sqlite3 &> /dev/null; then
        log_error "sqlite3 не установлен. Установите: brew install sqlite3"
        exit 1
    fi
    
    log_success "Все зависимости установлены"
}

# Главная функция
main() {
    check_dependencies
    run_test_pipeline
}

# Запуск скрипта
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
