#!/bin/bash
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
exec 9>"${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/k3clean-window.lock"
flock -w 2 9 || exit 0
scripts/postgres.sh start 9>&- >/dev/null || echo 'Riwayat lokal belum tersedia.' >&2
source scripts/env.sh
export WEBKIT_DISABLE_DMABUF_RENDERER=1
exec .local/bin/k3guard-android-cleaner
