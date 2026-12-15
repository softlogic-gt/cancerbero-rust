#!/usr/bin/env sh
# Regenerates parity/fixtures from the PHP package, inside Docker.
# Starts a throwaway MySQL (the migrations use MySQL-only SQL) and removes it on exit.
# Usage: parity/run.sh [case ...]
set -eu

dir=$(cd "$(dirname "$0")" && pwd)
network=csgt-cancerbero-parity
database=csgt-cancerbero-parity-mysql

cleanup() {
    docker rm -f "$database" >/dev/null 2>&1 || true
    docker network rm "$network" >/dev/null 2>&1 || true
}
trap cleanup EXIT INT TERM
cleanup

docker build --quiet --tag csgt-cancerbero-parity "$dir" >/dev/null
docker network create "$network" >/dev/null
docker run --detach --name "$database" --network "$network" \
    --env MYSQL_ROOT_PASSWORD=password --env MYSQL_DATABASE=parity \
    mysql:8.4 >/dev/null

until docker exec "$database" mysqladmin ping --host 127.0.0.1 --user root --password=password --silent >/dev/null 2>&1; do
    sleep 1
done

docker run --rm \
    --user "$(id -u):$(id -g)" \
    --network "$network" \
    --env COMPOSER_HOME=/tmp/composer \
    --env PARITY_DB_HOST="$database" \
    --volume "$dir":/parity \
    --workdir /parity \
    csgt-cancerbero-parity \
    sh -c 'composer install --quiet --no-interaction --no-progress ${PARITY_COMPOSER_FLAGS:-} && php generate.php "$@"' -- "$@"
