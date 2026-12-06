#!/bin/bash
# Builds the Rust core as a static library for the platform Xcode is currently building.
set -euo pipefail

if [ -f "$HOME/.cargo/env" ]; then
  source "$HOME/.cargo/env"
fi
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

ROOT="${PROJECT_DIR:-$(cd "$(dirname "$0")/.." && pwd)}"
CRATE="$ROOT/rust_core"
export CARGO_TARGET_DIR="$CRATE/target"
PLATFORM="${PLATFORM_NAME:-iphonesimulator}"
OUT="$CARGO_TARGET_DIR/universal/$PLATFORM"
LIB="libroad_of_feathers_core.a"

# Xcode's environment would otherwise leak macOS SDK settings into the iOS cross build.
unset SDKROOT MACOSX_DEPLOYMENT_TARGET

mkdir -p "$OUT"
cd "$CRATE"

if [ "$PLATFORM" = "iphoneos" ]; then
  cargo build --release --target aarch64-apple-ios
  cp "$CARGO_TARGET_DIR/aarch64-apple-ios/release/$LIB" "$OUT/$LIB"
else
  LIBS=()
  for ARCH in ${ARCHS:-arm64 x86_64}; do
    case "$ARCH" in
      arm64) TARGET=aarch64-apple-ios-sim ;;
      x86_64) TARGET=x86_64-apple-ios ;;
      *) continue ;;
    esac
    cargo build --release --target "$TARGET"
    LIBS+=("$CARGO_TARGET_DIR/$TARGET/release/$LIB")
  done
  lipo -create "${LIBS[@]}" -output "$OUT/$LIB"
fi
