#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) Praneeth Reddy
# Packages RivoOffice.app into an unsigned-friendly .dmg and .zip for arm64 or x64.
set -euo pipefail
cd "$(dirname "$0")/../.."

ARCH="${1:-arm64}"
TARGET="${2:-aarch64-apple-darwin}"
DIST="target/dist"
APP="$DIST/macos-${ARCH}/RivoOffice.app"

rm -rf "$DIST/macos-${ARCH}"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "target/${TARGET}/release/rivooffice" "$APP/Contents/MacOS/rivooffice"
cp "target/${TARGET}/release/rivooffice-mcp" "$APP/Contents/MacOS/rivooffice-mcp"
chmod +x "$APP/Contents/MacOS/rivooffice" "$APP/Contents/MacOS/rivooffice-mcp"
cp "packaging/macos/Info.plist" "$APP/Contents/Info.plist"
cp "build/icon.icns" "$APP/Contents/Resources/AppIcon.icns"

# Ad-hoc sign with hardened runtime entitlements so Apple Silicon runs smoothly without a paid cert.
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --options runtime \
    --entitlements crates/rivo-office-app/macos/rivooffice.entitlements \
    --sign - "$APP" || true
fi

ditto -c -k --keepParent "$APP" "$DIST/RivoOffice-macOS-${ARCH}.zip"

if command -v hdiutil >/dev/null 2>&1; then
  DMG_STAGE="$DIST/dmg-${ARCH}"
  rm -rf "$DMG_STAGE"
  mkdir -p "$DMG_STAGE"
  cp -R "$APP" "$DMG_STAGE/"
  ln -s /Applications "$DMG_STAGE/Applications"
  hdiutil create -volname "RivoOffice" -srcfolder "$DMG_STAGE" -ov -format UDZO \
    "$DIST/RivoOffice-macOS-${ARCH}.dmg"
fi
echo "Packaged macOS ${ARCH} artifacts in $DIST"
