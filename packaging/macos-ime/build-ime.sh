#!/usr/bin/env bash
# Build dist/UnikeyRS.app, an InputMethodKit input method (no Accessibility permission needed).
# Install with packaging/macos-ime/install.sh.
set -euo pipefail
cd "$(dirname "$0")/../.."

VERSION=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json,sys; print([p for p in json.load(sys.stdin)["packages"] if p["name"]=="unikey-ffi"][0]["version"])')
TARGET_DIR=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json,sys; print(json.load(sys.stdin)["target_directory"])')
APP=dist/UnikeyRS.app
SRC=packaging/macos-ime
WORK=dist/ime-build

rm -rf "$APP" "$WORK"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$WORK"

# Keep the builder's home directory out of the binary.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$PWD=. --remap-path-prefix=$HOME=~"
for t in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target list --installed | grep -qx "$t" || rustup target add "$t" >/dev/null
  cargo build --release -p unikey-ffi --target "$t"
done
lipo -create -output "$WORK/libunikey_ffi.a" \
  "$TARGET_DIR"/aarch64-apple-darwin/release/libunikey_ffi.a \
  "$TARGET_DIR"/x86_64-apple-darwin/release/libunikey_ffi.a

# Swift front-end, once per architecture, then merged.
for arch in arm64 x86_64; do
  swiftc -O -target "$arch-apple-macos11.0" \
    -import-objc-header "$SRC/Sources/Bridging-Header.h" -Xcc -Icrates/unikey-ffi/include \
    "$SRC"/Sources/*.swift \
    -L "$WORK" -lunikey_ffi -liconv \
    -framework Cocoa -framework InputMethodKit \
    -o "$WORK/UnikeyRS-$arch"
done
lipo -create -output "$APP/Contents/MacOS/UnikeyRS" "$WORK/UnikeyRS-arm64" "$WORK/UnikeyRS-x86_64"

# Display name shown in the input source list and menu.
for lang in en vi Base; do
  mkdir -p "$APP/Contents/Resources/$lang.lproj"
  cp "$SRC/Resources/InfoPlist.strings" "$APP/Contents/Resources/$lang.lproj/InfoPlist.strings"
done

sed "s/@VERSION@/$VERSION/g" "$SRC/Info.plist.in" > "$APP/Contents/Info.plist"

# Menu bar icon: "VI" template image.
swiftc -O -o "$WORK/make-input-icon" "$SRC/make-input-icon.swift"
"$WORK/make-input-icon" "$APP/Contents/Resources/icon.tiff"

# Same signing rules as build-app.sh.
IDENTITY="${CODESIGN_IDENTITY:-}"
if [ -z "$IDENTITY" ]; then
  if security find-identity -p codesigning 2>/dev/null | grep -q '"Unikey-RS Local"'; then
    IDENTITY="Unikey-RS Local"
  else
    IDENTITY="-"
    echo "warning: ad-hoc signature (set CODESIGN_IDENTITY for a stable one)" >&2
  fi
fi
codesign --force --sign "$IDENTITY" --options runtime "$APP"
codesign --verify --strict "$APP"
rm -rf "$WORK"
echo "Built $APP"
