#!/usr/bin/env bash
set -euo pipefail

echo "=========================================="
echo "  Twin City Legends - 1-Click VPS Setup"
echo "=========================================="

# 1. Install Docker if not installed
if ! command -v docker >/dev/null 2>&1; then
  echo "[1/4] Installing Docker..."
  curl -fsSL https://get.docker.com | sh
  systemctl enable --now docker || true
else
  echo "[1/4] Docker already installed."
fi

# 2. Detect public IP
PUBLIC_IP="${1:-$(curl -fsS --max-time 5 https://api.ipify.org || curl -fsS --max-time 5 https://ifconfig.me || echo "127.0.0.1")}"
echo "[2/4] Detected VPS Public IP: ${PUBLIC_IP}"

# 3. Create .env with defaults if not present
if [ ! -f .env ]; then
  cat > .env <<EOF
CQ2_BIND_HOST=0.0.0.0
CQ2_GAME_HOST=${PUBLIC_IP}
CQ2_DATA=/app/data
CQ2_GM=youcefdz
CQ2_TZ=1
TCL_SERVER_NAME=Twin City Legends
TCL_EXP_RATE=10
TCL_GOLD_RATE=5
TCL_METEOR_CHANCE=0.04
TCL_DB_CHANCE=0.005
TCL_ADMIN_KEY=youcefdz2026
EOF
  echo "Created .env (edit .env anytime to change rates or admin key)."
else
  echo ".env already exists, keeping your saved settings."
fi

# 4. Open required firewall ports if UFW is active
if command -v ufw >/dev/null 2>&1; then
  echo "[3/4] Configuring UFW firewall (22, 8020, 5816, 9528)..."
  ufw allow 22/tcp >/dev/null 2>&1 || true
  ufw allow 8020/tcp >/dev/null 2>&1 || true
  ufw allow 5816/tcp >/dev/null 2>&1 || true
  ufw allow 9528/tcp >/dev/null 2>&1 || true
fi

# 5. Build and start container
echo "[4/4] Building & starting Twin City Legends..."
docker compose up -d --build

ADMIN_KEY=$(grep '^TCL_ADMIN_KEY=' .env | cut -d= -f2- || echo "youcefdz2026")
echo ""
echo "=========================================="
echo "  LIVE! Twin City Legends is running 24/7"
echo "=========================================="
echo "  Server IP     : ${PUBLIC_IP}"
echo "  Ports         : 8020 (Auth), 5816 (Game), 9528 (Login/Admin)"
echo "  GM Dashboard  : http://${PUBLIC_IP}:9528/admin?key=${ADMIN_KEY}"
echo "  View Logs     : docker compose logs -f"
echo "=========================================="
