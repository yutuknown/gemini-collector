#!/bin/bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")" && pwd)"
BUNDLE_DIR="$PROJECT_DIR/src-tauri/target/release/bundle"
RELEASE_DIR="$PROJECT_DIR/release"
APP_NAME="gemini-collector"
APP_PATH="$BUNDLE_DIR/macos/$APP_NAME.app"

# Ensure Cargo is in PATH
export PATH="$HOME/.cargo/bin:$PATH"

cleanup() {
    echo "[clean] Cleaning up compilation artifacts..."
    rm -rf "$PROJECT_DIR/dist"
    rm -rf "$BUNDLE_DIR"
    echo "[clean] Done"
}

echo "=== Gemini Collector DMG Build ==="
echo "Project Directory: $PROJECT_DIR"
echo

# ── 1. Frontend Build ──────────────────────────────────────────────────────────────
echo "[1/3] Building frontend..."
npm run build --silent
echo "      Done"

# ── 2. Tauri Build .app ───────────────────────────────────────────────────────
echo "[2/3] Building Tauri .app..."
npx tauri build --bundles app 2>&1 | grep -E "^   (Compiling|Finished|Bundling|error)" || true
echo "      Done: $APP_PATH"

# ── 3. Create DMG → release/ ───────────────────────────────────────────────────
echo "[3/3] Creating DMG..."
mkdir -p "$RELEASE_DIR"

VERSION="$(plutil -p "$APP_PATH/Contents/Info.plist" | grep CFBundleShortVersionString | awk -F'"' '{print $4}')"
ARCH="$(uname -m)"
DMG_NAME="${APP_NAME}_${VERSION}_${ARCH}.dmg"
DMG_PATH="$RELEASE_DIR/$DMG_NAME"

# ad-hoc signature to avoid macOS "damaged" error
codesign --force --deep --sign - "$APP_PATH" 2>/dev/null && \
    echo "      ad-hoc signature completed" || \
    echo "      signature skipped (codesign unavailable)"

TMP_DMG_DIR="$(mktemp -d)"
cp -r "$APP_PATH" "$TMP_DMG_DIR/"
ln -s /Applications "$TMP_DMG_DIR/Applications"

hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$TMP_DMG_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH" 2>/dev/null

rm -rf "$TMP_DMG_DIR"

# ── Cleanup Intermediate Artifacts ──────────────────────────────────────────────────────────────
cleanup

echo
echo "=== Build Complete ==="
ls -lh "$DMG_PATH"
echo "Output: $DMG_PATH"
