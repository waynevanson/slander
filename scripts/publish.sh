#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

DB_NAME="${SPACETIMEDB_DB_NAME:-lan-night}"
SERVER="${SPACETIMEDB_HOST:-http://127.0.0.1:3000}"

# Publish the module, then regenerate the checked-in Rust bindings from the
# exact module source that was accepted by the database.
spacetime publish "$DB_NAME" \
  --module-path server \
  --server "$SERVER" \
  --yes=all

spacetime generate \
  --lang rust \
  --module-path server \
  --out-dir game/src/module_bindings \
  --yes

echo "Published $DB_NAME and regenerated game/src/module_bindings."
