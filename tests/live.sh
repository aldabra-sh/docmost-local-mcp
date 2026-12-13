#!/usr/bin/env bash
# Disposable server, database and client state. No existing account required.
set -euo pipefail
cd "$(dirname "$0")/.."
export DOCMOST_TEST_SECRET="$(openssl rand -hex 32)"
project="docmost-mcp-test-$(openssl rand -hex 6)"
compose() { docker compose -p "$project" -f tests/compose.yml "$@"; }
trap 'compose down -v' EXIT
compose up -d
address=$(compose port docmost 3000)
curl --silent --show-error --fail --retry 45 --retry-delay 2 --retry-all-errors \
  --max-time 5 "http://$address/api/health" >/dev/null
DOCMOST_DISABLE_KEYRING=1 DOCMOST_TEST_PORT="${address##*:}" \
  cargo test --locked --no-default-features --test live_docmost -- --ignored --nocapture
