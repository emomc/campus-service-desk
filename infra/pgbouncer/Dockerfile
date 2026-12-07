FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends pgbouncer ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY pgbouncer.ini /etc/pgbouncer/pgbouncer.ini
COPY entrypoint.sh /usr/local/bin/pgbouncer-entrypoint
RUN chmod 0755 /usr/local/bin/pgbouncer-entrypoint \
    && mkdir -p /var/run/pgbouncer \
    && chown -R postgres:postgres /var/run/pgbouncer /etc/pgbouncer

USER postgres
ENTRYPOINT ["/usr/local/bin/pgbouncer-entrypoint"]

