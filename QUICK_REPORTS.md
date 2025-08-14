# 📝 Быстрое получение отчетов о проверках

## 🚀 **Как получить отчет**

### **1. Автоматически (рекомендуется)**
Pipeline **автоматически создает отчет** при каждом запуске:
```bash
./bin/quick-test-pipeline.sh
```

### **2. Просмотр последнего отчета**
```bash
# Последний отчет
cat verification_report_*.txt | tail -1

# Или по имени файла
ls -t verification_report_*.txt | head -1 | xargs cat
```

## 📋 **Что содержится в отчете**

- ✅ **Конфигурация** - имя, символ, покупка, airdrop
- ✅ **Результаты в БД** - токен, слот, создатель, gas
- ✅ **Статистика операций** - количество buy/sell
- ✅ **Последние операции** - детальная таблица
- ✅ **Сравнение** - совпадение конфигурации с результатами
- ✅ **Созданные файлы** - пути к файлам
- ✅ **Время выполнения** - начало и завершение

## 📍 **Где найти файлы**

### **Отчеты о проверках:**
```bash
verification_report_20250813_152243.txt
verification_report_20250813_151544.txt
verification_report_20250813_150935.txt
```

### **Конфигурации:**
```bash
test_config_20250813_152124.json
test_config_20250813_151424.json
test_config_20250813_150819.json
```

### **CSV экспорт:**
```bash
trades_20250813_152243.csv
mints_20250813_152243.csv
```

## 🔍 **Быстрые команды**

### **Просмотр всех отчетов:**
```bash
ls -la verification_report_*.txt
```

### **Поиск успешных тестов:**
```bash
grep -l "ПОЛНОЕ СОВПАДЕНИЕ" verification_report_*.txt
```

### **Поиск проблемных тестов:**
```bash
grep -l "ЧАСТИЧНОЕ СОВПАДЕНИЕ" verification_report_*.txt
```

### **Статистика по всем тестам:**
```bash
echo "Всего отчетов: $(ls verification_report_*.txt | wc -l)"
echo "Полных совпадений: $(grep -l 'ПОЛНОЕ СОВПАДЕНИЕ' verification_report_*.txt | wc -l)"
```

## 📊 **Пример отчета**

```
=== ОТЧЕТ О ПРОВЕРКЕ PUMP.FUN PLUGIN ===
Время проверки: Wed Aug 13 15:22:43 EDT 2025
Конфигурация: test_config_20250813_152124.json

📋 КОНФИГУРАЦИЯ:
==================
Имя: SafeMoon
Символ: MOON
Покупка: 3.92 SOL
Airdrop: 15.5 SOL

📊 РЕЗУЛЬТАТЫ В БАЗЕ ДАННЫХ:
=============================
✅ Токен найден:
   Имя: SafeMoon
   Символ: MOON
   Слот: 43
   Создатель: APYvugjx3VpmjrcJuHmJBhrSs7SH5SHim9CdTCuVQ9EP
   Gas: 124229

🎉 ПОЛНОЕ СОВПАДЕНИЕ! Токен создан корректно.
```

## 🎯 **Частые задачи**

### **Проверить последний тест:**
```bash
latest_report=$(ls -t verification_report_*.txt | head -1)
echo "Последний отчет: $latest_report"
cat "$latest_report"
```

### **Найти токен по имени:**
```bash
grep -l "SafeMoon" verification_report_*.txt
```

### **Создать сводку:**
```bash
{
    echo "=== СВОДКА ПО ВСЕМ ТЕСТАМ ==="
    for f in verification_report_*.txt; do
        echo "=== $(basename "$f") ==="
        grep -E "(Имя:|Символ:|ПОЛНОЕ СОВПАДЕНИЕ)" "$f"
        echo ""
    done
} > summary_$(date +%Y%m%d_%H%M%S).txt
```

---

**💡 Совет:** Запускайте pipeline с логированием для сохранения полного вывода:
```bash
./bin/quick-test-pipeline.sh 2>&1 | tee test_run_$(date +%Y%m%d_%H%M%S).log
```
