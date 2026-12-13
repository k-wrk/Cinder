#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(awk -F '"' '/^version =/{print $2; exit}' Cargo.toml)"
APP_NAME="Cinder"
BUNDLE_ID="dev.kwrk.cinder"
DIST_DIR="$ROOT_DIR/dist"
APP_BUNDLE="$DIST_DIR/${APP_NAME}.app"
DMG_STAGING="$DIST_DIR/dmg-staging"
DMG_OUT="$DIST_DIR/${APP_NAME}-${VERSION}-macOS.dmg"

BINARY_PATH="${CINDER_BIN:-$ROOT_DIR/target/release/cinder}"

if [ -z "${CINDER_BIN:-}" ]; then
    echo "==> Building ${APP_NAME} v${VERSION} (release)..."
    cargo build --release
else
    echo "==> Using prebuilt binary: ${BINARY_PATH}"
fi

echo "==> Assembling ${APP_BUNDLE}..."
rm -rf "$APP_BUNDLE" "$DMG_STAGING" "$DMG_OUT"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

cp "$BINARY_PATH" "$APP_BUNDLE/Contents/MacOS/${APP_NAME}"
chmod +x "$APP_BUNDLE/Contents/MacOS/${APP_NAME}"
cp "$ROOT_DIR/assets/Cinder.icns" "$APP_BUNDLE/Contents/Resources/Cinder.icns"

cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>${APP_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>Cinder</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSDesktopFolderUsageDescription</key>
    <string>Cinder needs access to inspect and clean large files and project caches.</string>
    <key>NSDocumentsFolderUsageDescription</key>
    <string>Cinder needs access to inspect large documents and workspace folders.</string>
    <key>NSDownloadsFolderUsageDescription</key>
    <string>Cinder needs access to inspect large downloads.</string>
</dict>
</plist>
EOF

echo "==> Packaging ${DMG_OUT}..."
mkdir -p "$DMG_STAGING"
cp -R "$APP_BUNDLE" "$DMG_STAGING/"
ln -s /Applications "$DMG_STAGING/Applications"

hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$DMG_STAGING" \
    -ov \
    -format UDZO \
    "$DMG_OUT" >/dev/null

rm -rf "$DMG_STAGING"

echo ""
echo "Done!"
echo "  App bundle: $APP_BUNDLE"
echo "  Installer:  $DMG_OUT"
