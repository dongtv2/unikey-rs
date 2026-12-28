#!/usr/bin/env bash
# Install the input method for the current user and ask the system to pick it up.
set -euo pipefail
cd "$(dirname "$0")/../.."
DEST="$HOME/Library/Input Methods"
mkdir -p "$DEST"
pkill -x UnikeyRS 2>/dev/null || true
rm -rf "$DEST/UnikeyRS.app"
cp -R dist/UnikeyRS.app "$DEST/"
echo "Installed to $DEST/UnikeyRS.app"
echo "Next: System Settings > Keyboard > Text Input > Input Sources > + > Vietnamese > Unikey-RS."
echo "If it is not listed, log out and back in once."
