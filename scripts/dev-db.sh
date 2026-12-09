#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
mkdir -p .spacetime/data

exec spacetime start \
  --listen-addr "${SPACETIMEDB_LISTEN_ADDR:-127.0.0.1:3000}" \
  --data-dir .spacetime/data \
  --non-interactive
