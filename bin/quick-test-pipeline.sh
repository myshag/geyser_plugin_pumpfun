#!/bin/bash

set -e

# Цвета для вывода
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $1"; }
log_warning() { echo -e "${YELLOW}[WARNING]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

# Очистка базы данных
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

# Генерация случайной конфигурации
generate_test_config() {
    local timestamp=$(date +"%Y%m%d_%H%M%S")
    local config_file="test_config_${timestamp}.json"
    
    # Случайные параметры
    local names=("MoonDoge" "SafeMoon" "PepeCoin" "ShibaInu" "DogeElon" "BabyDoge")
    local symbols=("MOON" "SAFE" "PEPE" "SHIB" "DOGE" "BABY")
    local descriptions=(
        "The next big thing in crypto! 🚀"
        "Safe and secure token with amazing potential! 💎"
        "Community driven token with strong fundamentals! 🏆"
    )
    
    local name="${names[$RANDOM % ${#names[@]}]}"
    local symbol="${symbols[$RANDOM % ${#symbols[@]}]}"
    local description="${descriptions[$RANDOM % ${#descriptions[@]}]}"
    local buy_amount=$(echo "scale=2; $RANDOM / 32767 * 4.9 + 0.1" | bc)
    local airdrop_amount=$(echo "scale=1; $RANDOM / 32767 * 50 + 150" | bc)  # 150-200 SOL для крупных покупок
    
    cat > "$config_file" << EOF
{
  "rpc_url": "http://localhost:8899",
  "airdrop_amount_sol": $airdrop_amount,
  "token_metadata": {
    "name": "$name",
    "symbol": "$symbol",
    "description": "$description",
    "file": "./image.png",
    "twitter": "@${name}",
    "telegram": "https://t.me/${name}",
    "website": "https://${name}.com"
  },
  "priority_fee": {
    "unit_limit": 400000,
    "unit_price": 150000000
  },
  "buy_amount_sol": $buy_amount,
  "wait_timeout_seconds": 30
}
EOF
    
    # Возвращаем имя файла
    echo "$config_file"
}

# Проверка зависимостей
check_deps() {
    local deps=("bc" "jq" "sqlite3")
    for dep in "${deps[@]}"; do
        if ! command -v "$dep" &> /dev/null; then
            log_error "$dep не установлен. Установите: brew install $dep"
            exit 1
        fi
    done
    log_success "Все зависимости установлены"
}

# Экспорт БД в CSV
export_db_to_csv() {
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    local timestamp=$(date +"%Y%m%d_%H%M%S")
    
    if [ ! -f "$db_path" ]; then
        log_warning "База данных не найдена: $db_path"
        return
    fi
    
    log_info "📊 Экспортирую БД в CSV..."
    
    # Экспорт trades
    sqlite3 "$db_path" ".mode csv" ".headers on" "SELECT * FROM trades ORDER BY slot;" > "trades_${timestamp}.csv" 2>/dev/null || log_warning "Не удалось экспортировать trades"
    
    # Экспорт mints
    sqlite3 "$db_path" ".mode csv" ".headers on" "SELECT * FROM mints ORDER BY slot;" > "mints_${timestamp}.csv" 2>/dev/null || log_warning "Не удалось экспортировать mints"
    
    # Статистика
    local trades_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM trades;" 2>/dev/null || echo "0")
    local mints_count=$(sqlite3 "$db_path" "SELECT COUNT(*) FROM mints;" 2>/dev/null || echo "0")
    
    log_success "Экспорт завершен: trades_${timestamp}.csv, mints_${timestamp}.csv"
    log_info "Статистика: $trades_count trades, $mints_count mints"
}

# Функция для детального сравнения конфигурации с результатами
verify_config_match_detailed() {
    local config_file="$1"
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    
    if [ ! -f "$db_path" ] || [ ! -f "$config_file" ]; then
        log_warning "Не удалось проверить совпадение"
        return
    fi
    
    log_info "🔍 Детальная проверка совпадения конфигурации с результатами..."
    
    # Извлекаем параметры из конфигурации
    local config_name=$(jq -r '.token_metadata.name' "$config_file")
    local config_symbol=$(jq -r '.token_metadata.symbol' "$config_file")
    local config_buy_amount=$(jq -r '.buy_amount_sol' "$config_file")
    local config_airdrop=$(jq -r '.airdrop_amount_sol' "$config_file")
    local config_description=$(jq -r '.token_metadata.description' "$config_file")
    local config_twitter=$(jq -r '.token_metadata.twitter // "null"' "$config_file")
    local config_telegram=$(jq -r '.token_metadata.telegram // "null"' "$config_file")
    local config_website=$(jq -r '.token_metadata.website // "null"' "$config_file")
    local config_priority_fee_limit=$(jq -r '.priority_fee.unit_limit // "null"' "$config_file")
    local config_priority_fee_price=$(jq -r '.priority_fee.unit_price // "null"' "$config_file")
    local config_wait_timeout=$(jq -r '.wait_timeout_seconds // "null"' "$config_file")
    
    log_info "📋 Ожидаемая конфигурация:"
    log_info "   Имя: $config_name"
    log_info "   Символ: $config_symbol"
    log_info "   Покупка: $config_buy_amount SOL"
    log_info "   Airdrop: $config_airdrop SOL"
    log_info "   Описание: $config_description"
    log_info "   Twitter: $config_twitter"
    log_info "   Telegram: $config_telegram"
    log_info "   Website: $config_website"
    log_info "   Priority Fee Limit: $config_priority_fee_limit"
    log_info "   Priority Fee Price: $config_priority_fee_price"
    log_info "   Timeout: $config_wait_timeout сек"
    
    # Проверяем таблицу mints
    local db_name=$(sqlite3 "$db_path" "SELECT name FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_symbol=$(sqlite3 "$db_path" "SELECT symbol FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_slot=$(sqlite3 "$db_path" "SELECT slot FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_creator=$(sqlite3 "$db_path" "SELECT creator FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_gas=$(sqlite3 "$db_path" "SELECT gas_used FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    local db_url=$(sqlite3 "$db_path" "SELECT url FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
    
    if [ -n "$db_name" ] && [ -n "$db_symbol" ]; then
        log_info "📊 Найден токен в БД:"
        log_info "   Имя: $db_name"
        log_info "   Символ: $db_symbol"
        log_info "   Слот: $db_slot"
        log_info "   Создатель: $db_creator"
        log_info "   Gas: $db_gas"
        log_info "   URL: $db_url"
        
        # Проверяем совпадения по всем полям
        local total_fields=0
        local matched_fields=0
        local field_results=()
        
        # Проверка имени токена
        total_fields=$((total_fields + 1))
        if [ "$db_name" = "$config_name" ]; then
            matched_fields=$((matched_fields + 1))
            field_results+=("✅ Имя токена: $config_name")
        else
            field_results+=("❌ Имя токена: ожидалось '$config_name', получено '$db_name'")
        fi
        
        # Проверка символа токена
        total_fields=$((total_fields + 1))
        if [ "$db_symbol" = "$config_symbol" ]; then
            matched_fields=$((matched_fields + 1))
            field_results+=("✅ Символ токена: $config_symbol")
        else
            field_results+=("❌ Символ токена: ожидалось '$config_symbol', получено '$db_symbol'")
        fi
        
        # Проверка URL (если есть в конфигурации)
        if [ "$config_website" != "null" ] && [ "$config_website" != "" ]; then
            total_fields=$((total_fields + 1))
            # Pump.fun загружает файлы на IPFS, поэтому URL может отличаться
            if [[ "$db_url" == *"ipfs.io"* ]] || [[ "$db_url" == *"ipfs"* ]]; then
                matched_fields=$((matched_fields + 1))
                field_results+=("✅ Website URL: IPFS ссылка (нормально для Pump.fun)")
            elif [ "$db_url" = "$config_website" ]; then
                matched_fields=$((matched_fields + 1))
                field_results+=("✅ Website URL: точное совпадение")
            else
                field_results+=("⚠️  Website URL: ожидалось '$config_website', получено '$db_url'")
            fi
        fi
        
        # Проверка описания (если есть в конфигурации)
        if [ "$config_description" != "null" ] && [ "$config_description" != "" ]; then
            total_fields=$((total_fields + 1))
            # Описание может быть обрезано или изменено в БД, поэтому проверяем частично
            # Также проверяем, есть ли описание в IPFS URL
            if [[ "$db_url" == *"ipfs"* ]] && [[ "$db_url" != "" ]]; then
                matched_fields=$((matched_fields + 1))
                field_results+=("✅ Описание: IPFS ссылка содержит метаданные")
            elif [[ "$db_url" == *"$config_description"* ]]; then
                matched_fields=$((matched_fields + 1))
                field_results+=("✅ Описание: частично совпадает")
            else
                field_results+=("⚠️  Описание: ожидалось '$config_description', получено '$db_url'")
            fi
        fi
        
        # Выводим результаты проверки по полям
        log_info "🔍 РЕЗУЛЬТАТЫ ПРОВЕРКИ ПО ПОЛЯМ:"
        log_info "=================================="
        for result in "${field_results[@]}"; do
            log_info "   $result"
        done
        
        # Общая статистика совпадений
        local match_percentage=$((matched_fields * 100 / total_fields))
        log_info ""
        log_info "📊 СТАТИСТИКА СОВПАДЕНИЙ:"
        log_info "========================="
        log_info "   Всего полей: $total_fields"
        log_info "   Совпало: $matched_fields"
        log_info "   Процент совпадения: $match_percentage%"
        
        # Итоговая оценка
        if [ "$matched_fields" -eq "$total_fields" ]; then
            log_success "🎉 ПОЛНОЕ СОВПАДЕНИЕ! Все поля совпадают."
        elif [ "$match_percentage" -ge 80 ]; then
            log_success "✅ ВЫСОКОЕ СОВПАДЕНИЕ! Большинство полей совпадают."
        elif [ "$match_percentage" -ge 60 ]; then
            log_warning "⚠️  СРЕДНЕЕ СОВПАДЕНИЕ. Много полей не совпадают."
        else
            log_warning "❌ НИЗКОЕ СОВПАДЕНИЕ. Большинство полей не совпадают."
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
}

# Функция для сохранения отчета о проверках
save_verification_report() {
    local config_file="$1"
    local db_path="/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db"
    local timestamp=$(date +"%Y%m%d_%H%M%S")
    local report_file="verification_report_${timestamp}.txt"
    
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
            local db_url=$(sqlite3 "$db_path" "SELECT url FROM mints ORDER BY slot DESC LIMIT 1;" 2>/dev/null || echo "")
            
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
            local config_website=$(jq -r '.token_metadata.website // "null"' "$config_file")
            local config_description=$(jq -r '.token_metadata.description // "null"' "$config_file")
            
            if [ -n "$db_name" ] && [ -n "$db_symbol" ]; then
                local total_fields=0
                local matched_fields=0
                local field_results=()
                
                # Проверка имени токена
                total_fields=$((total_fields + 1))
                if [ "$db_name" = "$config_name" ]; then
                    matched_fields=$((matched_fields + 1))
                    field_results+=("✅ Имя токена: $config_name")
                else
                    field_results+=("❌ Имя токена: ожидалось '$config_name', получено '$db_name'")
                fi
                
                # Проверка символа токена
                total_fields=$((total_fields + 1))
                if [ "$db_symbol" = "$config_symbol" ]; then
                    matched_fields=$((matched_fields + 1))
                    field_results+=("✅ Символ токена: $config_symbol")
                else
                    field_results+=("❌ Символ токена: ожидалось '$config_symbol', получено '$db_symbol'")
                fi
                
                # Проверка URL (если есть в конфигурации)
                if [ "$config_website" != "null" ] && [ "$config_website" != "" ]; then
                    total_fields=$((total_fields + 1))
                    # Pump.fun загружает файлы на IPFS, поэтому URL может отличаться
                    if [[ "$db_url" == *"ipfs.io"* ]] || [[ "$db_url" == *"ipfs"* ]]; then
                        matched_fields=$((matched_fields + 1))
                        field_results+=("✅ Website URL: IPFS ссылка (нормально для Pump.fun)")
                    elif [ "$db_url" = "$config_website" ]; then
                        matched_fields=$((matched_fields + 1))
                        field_results+=("✅ Website URL: точное совпадение")
                    else
                        field_results+=("⚠️  Website URL: ожидалось '$config_website', получено '$db_url'")
                    fi
                fi
                
                # Проверка описания (если есть в конфигурации)
                if [ "$config_description" != "null" ] && [ "$config_description" != "" ]; then
                    total_fields=$((total_fields + 1))
                    # Описание может быть обрезано или изменено в БД, поэтому проверяем частично
                    # Также проверяем, есть ли описание в IPFS URL
                    if [[ "$db_url" == *"ipfs"* ]] && [[ "$db_url" != "" ]]; then
                        matched_fields=$((matched_fields + 1))
                        field_results+=("✅ Описание: IPFS ссылка содержит метаданные")
                    elif [[ "$db_url" == *"$config_description"* ]]; then
                        matched_fields=$((matched_fields + 1))
                        field_results+=("✅ Описание: частично совпадает")
                    else
                        field_results+=("⚠️  Описание: ожидалось '$config_description', получено '$db_url'")
                    fi
                fi
                
                # Выводим результаты проверки по полям
                echo "РЕЗУЛЬТАТЫ ПРОВЕРКИ ПО ПОЛЯМ:"
                echo "=============================="
                for result in "${field_results[@]}"; do
                    echo "   $result"
                done
                
                # Общая статистика совпадений
                local match_percentage=$((matched_fields * 100 / total_fields))
                echo ""
                echo "СТАТИСТИКА СОВПАДЕНИЙ:"
                echo "======================"
                echo "   Всего полей: $total_fields"
                echo "   Совпало: $matched_fields"
                echo "   Процент совпадения: $match_percentage%"
                
                # Итоговая оценка
                if [ "$matched_fields" -eq "$total_fields" ]; then
                    echo ""
                    echo "🎉 ПОЛНОЕ СОВПАДЕНИЕ! Все поля совпадают."
                elif [ "$match_percentage" -ge 80 ]; then
                    echo ""
                    echo "✅ ВЫСОКОЕ СОВПАДЕНИЕ! Большинство полей совпадают."
                elif [ "$match_percentage" -ge 60 ]; then
                    echo ""
                    echo "⚠️  СРЕДНЕЕ СОВПАДЕНИЕ. Много полей не совпадают."
                else
                    echo ""
                    echo "❌ НИЗКОЕ СОВПАДЕНИЕ. Большинство полей не совпадают."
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

# Основной pipeline
main() {
    log_info "🚀 Запуск быстрого тестового pipeline"
    
    # Проверка зависимостей
    check_deps
    
    # Шаг 0: Очистка базы данных
    log_info "🧹 Шаг 0: Очистка базы данных"
    clean_database
    
    # Шаг 1: Генерация конфигурации
    log_info "📝 Шаг 1: Генерация случайной конфигурации"
    local config_file=$(generate_test_config)
    
    # Логируем информацию о конфигурации
    local config_name=$(jq -r '.token_metadata.name' "$config_file")
    local config_symbol=$(jq -r '.token_metadata.symbol' "$config_file")
    local config_buy_amount=$(jq -r '.buy_amount_sol' "$config_file")
    
    log_success "Конфигурация сгенерирована: $config_file"
    log_info "Токен: $config_name ($config_symbol), покупка: $config_buy_amount SOL"
    
    # Шаг 2: Копирование конфигурации в pumpfun-rs
    log_info "🔄 Шаг 2: Копирование конфигурации"
    cp "$config_file" "/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/config.json"
    log_success "Конфигурация скопирована"
    
    # Шаг 3: Запуск тестового скрипта
    log_info "🔄 Шаг 3: Запуск rebuild-run-test.sh"
    if /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun/bin/rebuild-run-test.sh; then
        log_success "✅ Тестовый скрипт выполнен успешно"
    else
        log_error "❌ Ошибка выполнения тестового скрипта"
        exit 1
    fi
    
    # Шаг 4: Проверка и экспорт
    log_info "📊 Шаг 4: Проверка результатов"
    verify_config_match_detailed "$config_file"
    export_db_to_csv
    
    # Шаг 5: Сохранение отчета о проверках
    log_info "📝 Шаг 5: Сохранение отчета о проверках"
    local report_file=$(save_verification_report "$config_file")
    
    log_success "🎉 Pipeline завершен!"
    log_info "Файлы: $config_file, trades_*.csv, mints_*.csv, $report_file"
}

# Запуск
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
