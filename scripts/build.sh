#!/bin/bash
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
pnpm install --frozen-lockfile
pnpm run check
pnpm test
pnpm run build
source scripts/env.sh
(
  cd src-tauri
  cargo test --locked
  cargo build --locked
)
mkdir -p .local/bin
install -m700 src-tauri/target/debug/k3guard-android-cleaner .local/bin/cleaner.new
mv -f .local/bin/cleaner.new .local/bin/k3guard-android-cleaner
