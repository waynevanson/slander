#!/usr/bin/env bash
# Render the title screen under Xvfb to catch ECS, UI, and windowing startup
# regressions in CI or on a headless development box.
set -euo pipefail

cd "$(dirname "$0")/.."

GAME_BIN="${1:-}"
if [[ -z "${GAME_BIN}" ]]; then
  GAME_BIN="$(nix build .#game --no-link --print-out-paths | tail -1)/bin/lan-night"
fi

OUT="${2:-/tmp/slander-smoke.png}"
LOG="${3:-/tmp/slander-smoke.log}"

export WGPU_BACKEND="${WGPU_BACKEND:-vulkan}"
export LIBGL_ALWAYS_SOFTWARE=1

if command -v openbox >/dev/null 2>&1; then
  openbox >/tmp/slander-wm.log 2>&1 &
  wm_pid=$!
fi

rm -f "${OUT}"
SLANDER_SCREENSHOT="${OUT}" "${GAME_BIN}" >"${LOG}" 2>&1 &
game_pid=$!
cleanup() {
  kill "${game_pid}" 2>/dev/null || true
  wait "${game_pid}" 2>/dev/null || true
  if [[ -n "${wm_pid:-}" ]]; then
    kill "${wm_pid}" 2>/dev/null || true
  fi
}
trap cleanup EXIT

sleep 12

if ! kill -0 "${game_pid}" 2>/dev/null; then
  echo "Game exited before the screenshot was taken. Log:"
  cat "${LOG}"
  exit 1
fi

# Prefer Bevy's own framebuffer capture. Fall back to X only if the game did
# not reach the capture frame.
if [[ ! -s "${OUT}" ]]; then
  window_id=""
  if command -v xdotool >/dev/null 2>&1; then
    window_id="$(xdotool search --name 'Slander' | head -1 || true)"
  fi
  if [[ -n "${window_id}" ]]; then
    import -display "${DISPLAY}" -window "${window_id}" "${OUT}"
  else
    import -display "${DISPLAY}" -window root "${OUT}"
  fi
fi
echo "Wrote ${OUT}"

if grep -qE 'panicked|ERROR bevy|error\[' "${LOG}"; then
  echo "Game log contains errors:"
  tail -80 "${LOG}"
  exit 1
fi

echo "No panic/error lines detected."
