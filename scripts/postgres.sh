#!/bin/bash
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
source scripts/env.sh
service=k3clean-postgres.service
if [[ ${1:-} = serve ]]; then
  test -f "$PGDATA/.cleaner-local" || exit 1
  mkdir -pm700 "$PGHOST"
  exec postgres -D "$PGDATA"
fi
if [[ ${1:-} = stop ]]; then exec systemctl --user stop "$service"; fi
mkdir -pm700 "$PGHOST" "$(dirname "$PGDATA")"
exec 8>"$PGHOST/init.lock"; flock -w 15 8
if [[ ! -e "$PGDATA" ]]; then
  initdb -D "$PGDATA" -E UTF8 --locale=C.UTF-8 --auth-local=peer --auth-host=reject -U k3clean_owner
  cat >> "$PGDATA/postgresql.conf" <<CONF
listen_addresses = ''
unix_socket_directories = '$PGHOST'
unix_socket_permissions = 0700
port = $PGPORT
max_connections = 12
shared_buffers = '24MB'
jit = off
log_statement = 'none'
log_min_error_statement = panic
CONF
  printf 'cleaner %s k3clean_owner\ncleaner %s k3clean_app\n' "$(id -un)" "$(id -un)" > "$PGDATA/pg_ident.conf"
  printf 'local all k3clean_owner peer map=cleaner\nlocal k3cleaner k3clean_app peer map=cleaner\n' > "$PGDATA/pg_hba.conf"
  touch "$PGDATA/.cleaner-local"
fi
test -f "$PGDATA/.cleaner-local"
systemctl --user start "$service"
for i in {1..60};do if pg_isready -q -d postgres -U k3clean_owner;then break;fi;sleep .2;done
admin=(psql -X -v ON_ERROR_STOP=1 -U k3clean_owner -d postgres -Atc)
if [[ "$("${admin[@]}" "SELECT count(*) FROM pg_roles WHERE rolname='k3clean_app'")" = 0 ]];then
  createuser -U k3clean_owner --no-superuser --no-createdb --no-createrole k3clean_app
fi
if [[ "$("${admin[@]}" "SELECT count(*) FROM pg_database WHERE datname='k3cleaner'")" = 0 ]];then
  createdb -U k3clean_owner k3cleaner
fi
for migration in src-tauri/migrations/[0-9][0-9][0-9].sql; do
  psql -X -U k3clean_owner -d k3cleaner -q -v ON_ERROR_STOP=1 -f "$migration"
done
psql -X -Atc "select current_database(), current_user, inet_server_addr() is null, count(*) from cleaner.scans"
