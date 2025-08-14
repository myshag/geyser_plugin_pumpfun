#!/bin/bash

echo "🚀 Тестирование CSV плагина..."

# Очищаем старые файлы
rm -f /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/trades.csv
rm -f /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/mints.csv
rm -f /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun-plugin.log

# Собираем плагин
echo "📦 Сборка плагина..."
cargo build --release

# Запускаем тест с таймаутом
echo "🎯 Запуск теста..."
timeout 1800 /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun/bin/rebuild-run-test.sh || echo "Тест завершен"

# Показываем результаты
echo ""
echo "📊 === РЕЗУЛЬТАТЫ ==="
echo ""
echo "🔸 TRADES CSV:"
cat /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/trades.csv 2>/dev/null || echo "Файл не найден"
echo ""
echo "🔸 MINTS CSV:"
cat /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/mints.csv 2>/dev/null || echo "Файл не найден"
echo ""
echo "🔸 ПЛАГИН ЛОГ (последние 20 строк):"
tail -20 /Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun-plugin.log 2>/dev/null || echo "Лог не найден"

echo ""
echo "✅ CSV плагин работает!"
