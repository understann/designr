#!/usr/bin/env bash
set -euo pipefail

REPO="understann/designr"
APP_DEST="/Applications/designr.app"
VERSION="${1:-latest}"

ARCH="$(uname -m)"
if [ "$ARCH" = "aarch64" ]; then
  ARCH="arm64"
fi

if [ "$VERSION" = "latest" ]; then
  API_URL="https://api.github.com/repos/${REPO}/releases/latest"
else
  API_URL="https://api.github.com/repos/${REPO}/releases/tags/${VERSION}"
fi

echo "Fetching designr release metadata (${VERSION})..."
RELEASE_JSON="$(curl -fsSL -H "Accept: application/vnd.github+json" -H "User-Agent: designr-installer" "$API_URL")"
TAG="$(printf '%s' "$RELEASE_JSON" | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
ASSET_URL="$(printf '%s' "$RELEASE_JSON" | grep -oE "https://github.com/${REPO}/releases/download/[^\"]*macos-${ARCH}\.zip" | head -n 1 || true)"

if [ -z "$ASSET_URL" ]; then
  ASSET_URL="$(printf '%s' "$RELEASE_JSON" | grep -oE "https://github.com/${REPO}/releases/download/[^\"]*\.zip" | head -n 1 || true)"
fi

if [ -z "$ASSET_URL" ]; then
  echo "Error: could not find a macOS .zip release asset for ${TAG:-$VERSION}." >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading designr ${TAG} (${ARCH})..."
curl -fSL --progress-bar -o "${TMP_DIR}/designr.zip" "$ASSET_URL"

echo "Extracting designr.app..."
unzip -oq "${TMP_DIR}/designr.zip" -d "${TMP_DIR}/out"

if [ ! -d "${TMP_DIR}/out/designr.app" ]; then
  echo "Error: designr.app not found in downloaded archive." >&2
  exit 1
fi

echo "Installing to ${APP_DEST}..."
if [ -d "$APP_DEST" ]; then
  rm -rf "$APP_DEST"
fi
mv "${TMP_DIR}/out/designr.app" "$APP_DEST"
xattr -cr "$APP_DEST" 2>/dev/null || true

# Register designr:// URL scheme with macOS Launch Services
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$APP_DEST" 2>/dev/null || true

# Symlink bundled designr-cli (MCP server & CLI) into ~/.local/bin
if [ -x "${APP_DEST}/Contents/MacOS/designr-cli" ]; then
  mkdir -p "${HOME}/.local/bin"
  ln -sf "${APP_DEST}/Contents/MacOS/designr-cli" "${HOME}/.local/bin/designr-cli"
fi

echo ""
echo "Installed designr ${TAG} to ${APP_DEST}"
if [ -x "${APP_DEST}/Contents/MacOS/designr-cli" ]; then
  echo "Linked designr-cli -> ${HOME}/.local/bin/designr-cli"
fi
echo "Launch with: open -a designr"
