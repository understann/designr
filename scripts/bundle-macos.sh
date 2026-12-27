#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
ARCH="$(uname -m)"
if [ "$ARCH" = "aarch64" ]; then
  ARCH="arm64"
fi

echo "Building designr v${VERSION} (${ARCH})..."
cargo build --release --bin designr

DIST_DIR="${ROOT_DIR}/dist"
APP_DIR="${DIST_DIR}/designr.app"
rm -rf "$DIST_DIR"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp "target/release/designr" "${APP_DIR}/Contents/MacOS/designr"
chmod +x "${APP_DIR}/Contents/MacOS/designr"

if [ -f "assets/AppIcon.icns" ]; then
  cp "assets/AppIcon.icns" "${APP_DIR}/Contents/Resources/AppIcon.icns"
fi

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>designr</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>com.understann.designr</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>designr</string>
  <key>CFBundleDisplayName</key>
  <string>designr</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>13.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

# Ad-hoc sign so macOS Gatekeeper handles local launches cleanly
codesign --force --deep --sign - "$APP_DIR" 2>/dev/null || true

ZIP_NAME="designr-macos-${ARCH}.zip"
(cd "$DIST_DIR" && ditto -c -k --sequesterRsrc --keepParent "designr.app" "$ZIP_NAME")
(cd "$DIST_DIR" && shasum -a 256 "$ZIP_NAME" > "${ZIP_NAME}.sha256")

echo "Packaged: ${DIST_DIR}/${ZIP_NAME}"
cat "${DIST_DIR}/${ZIP_NAME}.sha256"
