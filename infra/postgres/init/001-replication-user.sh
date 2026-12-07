#!/bin/sh
set -eu

printf 'host replication %s 0.0.0.0/0 scram-sha-256\n' "$REPLICATION_USER" >> "$PGDATA/pg_hba.conf"
printf 'host replication %s ::/0 scram-sha-256\n' "$REPLICATION_USER" >> "$PGDATA/pg_hba.conf"

psql \
  --username "$POSTGRES_USER" \
  --dbname "$POSTGRES_DB" \
  --set=replication_user="$REPLICATION_USER" \
  --set=replication_password="$REPLICATION_PASSWORD" <<'SQL'
SELECT format(
  'CREATE ROLE %I WITH REPLICATION LOGIN PASSWORD %L',
  :'replication_user',
  :'replication_password'
)
\gexec
SQL

psql \
  --username "$POSTGRES_USER" \
  --dbname "$POSTGRES_DB" \
  --command 'SELECT pg_reload_conf()'

