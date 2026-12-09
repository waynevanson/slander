#!/usr/bin/env bash
set -euo pipefail

# Build the browser client and stage a static bundle in web/.
# Serve it over HTTP (not file://), e.g.:
#   python3 -m http.server -d web 8080

cd "$(dirname "$0")/.."

TARGET=wasm32-unknown-unknown
OUT_DIR=web/pkg
OUT_NAME=slander

VERSION="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)"
if [ -z "$VERSION" ]; then
  echo "could not read the wasm-bindgen version from Cargo.lock" >&2
  exit 1
fi

# The CLI and the wasm-bindgen crate must be the exact same version.
matches_version() {
  "$1" --version 2>/dev/null | grep -q " $VERSION$"
}

WASM_BINDGEN="$(command -v wasm-bindgen || true)"
if [ -z "$WASM_BINDGEN" ] || ! matches_version "$WASM_BINDGEN"; then
  WASM_BINDGEN="${CARGO_HOME:-$HOME/.cargo}/bin/wasm-bindgen"
  if [ ! -x "$WASM_BINDGEN" ] || ! matches_version "$WASM_BINDGEN"; then
    echo "installing wasm-bindgen-cli $VERSION"
    cargo install wasm-bindgen-cli --version "$VERSION" --locked
  fi
fi

cargo build --release --locked --target "$TARGET" -p lan-night

"$WASM_BINDGEN" \
  --target web \
  --no-typescript \
  --out-dir "$OUT_DIR" \
  --out-name "$OUT_NAME" \
  "target/$TARGET/release/lan-night.wasm"

echo "web bundle ready: $(pwd)/web"
