#!/bin/bash
# Debug-only screenshot helper: shots.sh <device-udid> <prefix> <lang> <screen> [level] ...
set -euo pipefail
cd "$(dirname "$0")/.."
DEV="$1"; PREFIX="$2"; LANG_ID="$3"; shift 3
BLOB=$(cd rust_core && CARGO_TARGET_DIR=target cargo run -q --release --example dev_save -- "${CLEARED:-13}" "$LANG_ID" | tail -1)
mkdir -p build/shots
for SCREEN in "$@"; do
  LEVEL=0
  if [[ "$SCREEN" == game:* ]]; then LEVEL="${SCREEN#game:}"; SCREEN=game; fi
  xcrun simctl terminate "$DEV" com.studio.roadoffeathers 2>/dev/null || true
  xcrun simctl spawn "$DEV" defaults write com.studio.roadoffeathers rof.vault "$BLOB"
  PLIST="$(xcrun simctl get_app_container "$DEV" com.studio.roadoffeathers data)/Library/Preferences/com.studio.roadoffeathers.plist"
  if [[ -f "$PLIST" ]]; then defaults write "${PLIST%.plist}" rof.vault -string "$BLOB"; fi
  xcrun simctl launch "$DEV" com.studio.roadoffeathers -screen "$SCREEN" -level "$LEVEL" >/dev/null
  sleep 3.2
  xcrun simctl io "$DEV" screenshot "build/shots/${PREFIX}_${SCREEN}${LEVEL}.png" >/dev/null 2>&1
  echo "build/shots/${PREFIX}_${SCREEN}${LEVEL}.png"
done
