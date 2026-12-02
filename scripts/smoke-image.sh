#!/usr/bin/env bash
set -euo pipefail

image="$1"
container="$(docker create --read-only --cap-drop ALL -p 127.0.0.1::3000 "${image}")"
trap 'docker rm -f "${container}" > /dev/null' EXIT

fail() {
    echo "$1" >&2
    docker logs "${container}" >&2
    exit 1
}

docker start "${container}" > /dev/null

for _ in {1..30}; do
    [[ "$(docker inspect -f '{{.State.Running}}' "${container}")" == true ]] || fail "${image} exited"
    probe="$(docker exec "${container}" /app/portfolio healthcheck 2>&1)" && healthy=1 && break
    sleep 1
done
[[ -n "${healthy:-}" ]] || fail "${image} never became healthy: ${probe}"

if docker exec -e PORTFOLIO_BIND=0.0.0.0:1 "${container}" /app/portfolio healthcheck > /dev/null 2>&1; then
    fail "healthcheck ignores PORTFOLIO_BIND"
fi

base="http://$(docker port "${container}" 3000/tcp)"
for path in /en-US /de-DE /css/main.css /js/app.js /fonts/bricolage-grotesque-latin-wght-normal.woff2 /favicon.ico; do
    size="$(curl --fail --silent --show-error --max-time 10 -o /dev/null -w '%{size_download}' "${base}${path}")" \
        || fail "${path} is not served"
    [[ "${size}" -gt 0 ]] || fail "${path} is empty"
done
