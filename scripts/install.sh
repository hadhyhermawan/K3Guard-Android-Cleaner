#!/bin/bash
# Register this checkout in the current desktop session, without sudo.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
base=$PWD
[[ -x .local/bin/k3guard-android-cleaner ]] || { echo 'Jalankan scripts/build.sh terlebih dahulu.' >&2; exit 1; }
[[ "$base" =~ ^/[A-Za-z0-9._/+-]+$ ]] || { echo 'Pilih jalur proyek tanpa spasi atau simbol khusus.' >&2; exit 1; }
unitdir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
appdir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$unitdir" "$appdir"
cat >"$unitdir/k3clean-postgres.service" <<UNIT
[Unit]
Description=K3Guard Android Cleaner - PostgreSQL lokal

[Service]
Type=simple
ExecStart=$base/scripts/postgres.sh serve
UMask=0077
Restart=on-failure
RestartSec=3
KillSignal=SIGINT
TimeoutStopSec=30
UNIT
systemctl --user daemon-reload
scripts/postgres.sh start
file="$appdir/com.k3guard.androidcleaner.desktop"
cat >"$file" <<DESKTOP
[Desktop Entry]
Type=Application
Name=K3Guard Android Cleaner
Comment=Periksa aplikasi dan RAM Android lewat USB
Exec=$base/scripts/start.sh
Icon=$base/src-tauri/icons/icon.png
Terminal=false
Categories=Utility;
StartupNotify=false
DESKTOP
chmod 700 "$file"
if [[ ${1:-} = --desktop ]]; then
  desktop=$(xdg-user-dir DESKTOP)
  if [[ -d "$desktop" && "$desktop" != "$HOME" ]]; then
    dest="$desktop/K3Guard Android Cleaner.desktop"
    install -m700 "$file" "$dest"
    gio set -t string "$dest" metadata::trusted true || true
  fi
fi
