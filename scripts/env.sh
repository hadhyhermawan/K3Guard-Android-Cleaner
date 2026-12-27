#!/bin/bash
base=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
sdk="$base/.sdk/usr"
if [[ -x "$sdk/lib/postgresql/18/bin/postgres" ]]; then
export PATH="$sdk/lib/postgresql/18/bin:$sdk/lib/rust-1.93/bin:$sdk/bin:$PATH"
export LD_LIBRARY_PATH="$sdk/lib/x86_64-linux-gnu:$sdk/lib/rust-1.93/lib:$sdk/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export PKG_CONFIG_PATH="$sdk/lib/x86_64-linux-gnu/pkgconfig:$sdk/share/pkgconfig"
export CPATH="$sdk/include:$sdk/include/x86_64-linux-gnu"
export LIBRARY_PATH="$sdk/lib/x86_64-linux-gnu:$sdk/lib:$sdk/lib/gcc/x86_64-linux-gnu/15"
export CARGO_HOME="$base/.cargo" CARGO_BUILD_JOBS=2
export CARGO_NET_RETRY=3 CARGO_HTTP_MULTIPLEXING=false CARGO_HTTP_TIMEOUT=45
elif command -v pg_config >/dev/null; then
  export PATH="$(pg_config --bindir):$PATH"
fi
export PGHOST="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/k3clean" PGPORT=55439 PGUSER=k3clean_app PGDATABASE=k3cleaner
export PGDATA="${XDG_DATA_HOME:-$HOME/.local/share}/k3guard-android-cleaner/postgres"
if [[ -x "$base/.local/bin/adb" ]]; then
  export CLEANER_ADB="$base/.local/bin/adb"
elif [[ -x "${ANDROID_HOME:-$HOME/Android/Sdk}/platform-tools/adb" ]]; then
  export CLEANER_ADB="${ANDROID_HOME:-$HOME/Android/Sdk}/platform-tools/adb"
else
  export CLEANER_ADB="$(command -v adb || true)"
fi
export CLEANER_BASE="$base"
