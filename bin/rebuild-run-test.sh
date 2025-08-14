#!/bin/bash
set -euo pipefail
export RUST_LOG=info
export PATH="/Users/aleksandrzapevalin/agave/target/debug:$PATH"
trap 'pkill -f solana-test-validator || true' EXIT
cd /Users/aleksandrzapevalin/MyProjects/geyser_plugin_pumpfun
cargo build --release
DB=/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun.db
LOG=/Users/aleksandrzapevalin/MyProjects/pumpfun-rs/scripts/pumpfun-plugin.log
PUMP_ROOT=/Users/aleksandrzapevalin/MyProjects/pumpfun-rs
: > "$LOG" || true
pkill -f solana-test-validator || true
sleep 1
cd "$PUMP_ROOT/scripts"
./pumpfun-test-validator.sh &
VAL_PID=$!
sleep 5
for i in $(seq 1 60); do
  if grep -q "notify_end_of_startup\|V1 tx\|V2 tx\|V3 tx" "$LOG" 2>/dev/null; then break; fi
  sleep 1
done

# Дополнительное ожидание для стабилизации валидатора
echo "Waiting for validator to stabilize..."
sleep 10

# Проверяем готовность валидатора через RPC
echo "Checking validator readiness..."
for i in $(seq 1 30); do
  if curl -s http://localhost:8899 -X POST -H "Content-Type: application/json" -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}' | grep -q '"result":"ok"'; then
    echo "Validator is ready!"
    break
  fi
  echo "Waiting for validator... $i/30"
  sleep 2
done
IMG="$PUMP_ROOT/image.png"
if [ ! -f "$IMG" ]; then
  echo "creating placeholder image.png"
  cat > "$PUMP_ROOT/.img.b64" <<'B64'
iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/58HAAMBAQAY3mHjAAAAAElFTkSuQmCC
B64
  base64 -D "$PUMP_ROOT/.img.b64" > "$IMG" || cp "$PUMP_ROOT/.img.b64" "$IMG" || true
  rm -f "$PUMP_ROOT/.img.b64" || true
fi
TEST="$PUMP_ROOT/target/debug/test"
# Всегда пересобираем debug-бинарь теста, чтобы подтянуть последние изменения
(cd "$PUMP_ROOT" && cargo build --bin test)
if [ -x "$TEST" ]; then (cd "$PUMP_ROOT" && "$TEST"); else echo "no test script found at $TEST"; fi
sleep 5
sqlite3 -header -column "$DB" "SELECT rowid,slot,block_time,tx_idx,signing_wallet,direction,base_coin,base_coin_amount,quote_coin_amount,virtual_token_balance_after,virtual_sol_balance_after FROM trades ORDER BY rowid DESC LIMIT 20;"
echo "=== mints ==="
sqlite3 -header -column "$DB" "SELECT token_mint_address,block_time,slot,tx_idx,creator,bundle_size,gas_used,name,symbol,url FROM mints ORDER BY rowid DESC LIMIT 20;"
echo "=== plugin log tail ==="
tail -n 200 "$LOG"
pkill -f solana-test-validator || true 