#!/usr/bin/env bash
set -e

# Twin City Legends — Linux VPS Launcher
export CQ2_BIND_HOST="${CQ2_BIND_HOST:-0.0.0.0}"
export CQ2_GAME_HOST="${CQ2_GAME_HOST:-$1}"
export CQ2_DATA="${CQ2_DATA:-./data}"
export CQ2_GM="${CQ2_GM:-youcefdz}"
export CQ2_TZ="${CQ2_TZ:-1}"
export TCL_SERVER_NAME="${TCL_SERVER_NAME:-Twin City Legends}"
export TCL_EXP_RATE="${TCL_EXP_RATE:-10}"
export TCL_GOLD_RATE="${TCL_GOLD_RATE:-5}"
export TCL_ADMIN_KEY="${TCL_ADMIN_KEY:-youcefdz2026}"

echo "Building Twin City Legends (release)..."
cargo build --release --manifest-path rust/Cargo.toml

echo "Starting $TCL_SERVER_NAME..."
exec ./rust/target/release/gaucho-server
