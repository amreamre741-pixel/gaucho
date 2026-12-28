#!/usr/bin/env bash
set -euo pipefail

echo "============================================"
echo "  Twin City Legends - Termux Android Server"
echo "============================================"

# Keep Android CPU awake when screen turns off
if command -v termux-wake-lock >/dev/null 2>&1; then
  termux-wake-lock || true
  echo "[OK] Termux wake-lock enabled."
fi

# Install Rust & Git if missing
if ! command -v cargo >/dev/null 2>&1; then
  echo "[1/3] Installing Rust & Git in Termux (first time only)..."
  pkg update -y
  pkg install -y git rust clang
fi

# Load custom .env if user created one
if [ -f .env ]; then
  set -a
  source .env
  set +a
fi

export CQ2_BIND_HOST="${CQ2_BIND_HOST:-0.0.0.0}"
if [ -n "${1:-}" ]; then
  export CQ2_GAME_HOST="$1"
fi
export CQ2_DATA="${CQ2_DATA:-./data}"
export CQ2_GM="${CQ2_GM:-youcefdz}"
export CQ2_TZ="${CQ2_TZ:-1}"
export TCL_SERVER_NAME="${TCL_SERVER_NAME:-Twin City Legends}"
export TCL_EXP_RATE="${TCL_EXP_RATE:-10}"
export TCL_GOLD_RATE="${TCL_GOLD_RATE:-5}"
export TCL_METEOR_CHANCE="${TCL_METEOR_CHANCE:-0.04}"
export TCL_DB_CHANCE="${TCL_DB_CHANCE:-0.005}"
export TCL_ADMIN_KEY="${TCL_ADMIN_KEY:-youcefdz2026}"

echo "[2/3] Building Twin City Legends (release)..."
cargo build --release --manifest-path rust/Cargo.toml

echo "[3/3] Starting $TCL_SERVER_NAME..."
echo "--------------------------------------------"
echo "  GM Dashboard (on phone Chrome):"
echo "  http://127.0.0.1:9528/admin?key=${TCL_ADMIN_KEY}"
echo "  Ports: 8020 (Auth) | 5816 (Game) | 9528 (Login/Admin)"
echo "--------------------------------------------"

exec ./rust/target/release/gaucho-server
