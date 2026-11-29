#!/usr/bin/env bash
set -euo pipefail

REPO="herjuus/gtk-audioplayback"
APP_NAME="gtk-audioplayback"
APP_ID="me.herjuus.gtk-audioplayback"
LAUNCHER_NAME="Audio Playback"
INSTALL_BIN="$HOME/.local/bin"
INSTALL_DESKTOP="$HOME/.local/share/applications"
INSTALL_ICONS="$HOME/.local/share/icons/hicolor"
VERSION=""
MINIMAL=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    -v|--version)
      VERSION="$2"
      shift 2
      ;;
    --minimal)
      MINIMAL=true
      shift
      ;;
    *)
      echo "Unknown option: $1"
      exit 1
      ;;
  esac
done

if [[ -z "$VERSION" ]]; then
  echo "📡 Fetching latest release version..."
  VERSION=$(curl -s "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')
  echo "🔖 Latest version is $VERSION"
fi

mkdir -p "$INSTALL_BIN"
TMP_DIR=$(mktemp -d)
cd "$TMP_DIR"

echo "⬇️  Downloading binary..."
curl -L "https://github.com/$REPO/releases/download/$VERSION/${APP_NAME}-x86_64.tar.gz" -o app.tar.gz

tar -xzf app.tar.gz
chmod +x $APP_NAME
mv $APP_NAME "$INSTALL_BIN/"

echo "✅ Installed $APP_NAME to $INSTALL_BIN"

if [ "$MINIMAL" = false ]; then
  mkdir -p "$INSTALL_DESKTOP"

  ICON="audio-input-microphone"
  if [ -d icons/hicolor ]; then
    echo "🎨 Installing icons..."
    mkdir -p "$INSTALL_ICONS"
    cp -r icons/hicolor/. "$INSTALL_ICONS/"
    # Only refresh an existing cache; creating one would hide icons added later.
    if [ -f "$INSTALL_ICONS/icon-theme.cache" ]; then
      gtk-update-icon-cache -q -t "$INSTALL_ICONS" 2>/dev/null || true
    fi
    ICON="$APP_ID"
  fi

  echo "🖥️  Installing .desktop launcher..."

  # The file name must match the application ID so GNOME can match the
  # running window (Wayland app_id) to this launcher and its icon.
  rm -f "$INSTALL_DESKTOP/${APP_NAME}.desktop"
  cat <<EOF > "$INSTALL_DESKTOP/${APP_ID}.desktop"
[Desktop Entry]
Type=Application
Name=$LAUNCHER_NAME
Comment=Lazy GUI wrapper for pw-loopback
Exec=$INSTALL_BIN/$APP_NAME
Icon=$ICON
Terminal=false
Categories=AudioVideo;Audio;
StartupNotify=true
EOF

    update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
fi

echo "🚀 Done! AudioPlayback is now installed."
