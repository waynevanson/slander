#!/usr/bin/env bash
set -euo pipefail

# The SpacetimeDB node must already be running; `devenv up` starts it and the
# `spacetime dev` watcher.
cd "$(dirname "$0")/.."

DB_NAME="${SPACETIMEDB_DB_NAME:-lan-night}"
SERVER="${SPACETIMEDB_HOST:-http://127.0.0.1:3000}"
MODULE_PATH="${SPACETIMEDB_MODULE_PATH:-server}"

# An explicitly empty SPACETIMEDB_BINDINGS_DIR skips binding generation.
if [ -n "${SPACETIMEDB_BINDINGS_DIR+x}" ]; then
  BINDINGS_DIR="$SPACETIMEDB_BINDINGS_DIR"
else
  BINDINGS_DIR="game/src/module_bindings"
fi

# Publish the module, then regenerate the checked-in Rust bindings from the
# exact module source that was accepted by the database.
spacetime publish "$DB_NAME" \
  --module-path "$MODULE_PATH" \
  --server "$SERVER" \
  --yes=all

if [ -n "$BINDINGS_DIR" ]; then
  spacetime generate \
    --lang rust \
    --module-path "$MODULE_PATH" \
    --out-dir "$BINDINGS_DIR" \
    --yes

  # The generator's raw output is not rustfmt-stable between toolchains.
  cargo fmt --all
  echo "Published $DB_NAME and regenerated $BINDINGS_DIR."
else
  echo "Published $DB_NAME."
fi
