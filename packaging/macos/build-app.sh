#!/usr/bin/env bash
# Build dist/Unikey-RS.app and dist/Unikey-RS-<version>.dmg (universal, signed, hardened runtime).
#   CODESIGN_IDENTITY="Developer ID Application: ..." to sign with a real certificate.
#   Without it, a local "Unikey-RS Local" code-signing certificate is used if present,
#   otherwise the app is signed ad-hoc.
set -euo pipefail
cd "$(dirname "$0")/../.."

export RUSTFLAGS="--remap-path-prefix=$HOME=/home --remap-path-prefix=$PWD=/src"
# Universal binary: Apple silicon + Intel.
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release --locked -p unikey-macos --target "$target"
done

META=$(cargo metadata --no-deps --format-version 1)
VERSION=$(python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"]=="unikey-macos"))' <<<"$META")
# CARGO_TARGET_DIR may move the build output out of ./target.
TARGET_DIR=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])' <<<"$META")
APP=dist/Unikey-RS.app
rm -rf "$APP" dist/icon.iconset
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/icon.iconset

lipo -create -output "$APP/Contents/MacOS/unikey-macos" \
    "$TARGET_DIR/aarch64-apple-darwin/release/unikey-macos" \
    "$TARGET_DIR/x86_64-apple-darwin/release/unikey-macos"
chmod 0755 "$APP/Contents/MacOS/unikey-macos"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist.in > "$APP/Contents/Info.plist"
install -m 0644 LICENSE "$APP/Contents/Resources/LICENSE"

python3 packaging/macos/make-icon.py dist/icon-1024.png
for size in 16 32 128 256 512; do
    sips -z $size $size dist/icon-1024.png --out "dist/icon.iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) dist/icon-1024.png \
        --out "dist/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns dist/icon.iconset -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf dist/icon.iconset dist/icon-1024.png

# A stable identity keeps macOS privacy permissions across rebuilds; ad-hoc signatures
# change every build, so the granted permission is lost each time.
IDENTITY=${CODESIGN_IDENTITY:-}
if [ -z "$IDENTITY" ] && security find-identity -p codesigning | grep -q '"Unikey-RS Local"'; then
    IDENTITY="Unikey-RS Local"
fi
IDENTITY=${IDENTITY:--}
echo "Signing with: $IDENTITY"
codesign --force --deep --options runtime --sign "$IDENTITY" "$APP"
codesign --verify --deep --strict "$APP"

DMG="dist/Unikey-RS-$VERSION.dmg"
STAGE=$(mktemp -d)
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -quiet -volname "Unikey-RS" -srcfolder "$STAGE" -format UDZO "$DMG"
rm -rf "$STAGE"

echo "Built $APP and $DMG"
