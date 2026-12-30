#!/bin/sh
# 🌐️ Serves a site folder as plain files and runs the live journeys against it. Usage (repo root): sh <this file> [folder] [journeys, e.g. 1,4,9]
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun="$(command -v bun || ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
folder="$HOME/Documents/3d-to-2d.semio-tech.com"
case "$1" in */*|.) folder="$(cd "$1" && pwd)" || exit 2; shift ;; esac
[ -f "$folder/index.html" ] || { echo "$folder holds no index.html: there is no site to test" >&2; exit 2; }
port="${SEMIO_SITE_PORT:-60365}"
out="${SEMIO_SITE_JOURNEY_OUTPUT:-$ticket/🗑️generated/site-journey}"
mkdir -p "$out"
: > "$out/server.log"
"$bun" "$ticket/../../☀️06/REMODEL-PLUGIN-END-TO-END/📜️pages-server.mjs" "$folder" "$port" > "$out/server.log" 2>&1 &
server=$!
trap 'kill $server 2>/dev/null' EXIT INT TERM
tries=0
origin=
ready() {
  if [ -z "$origin" ]; then
    IFS= read -r line < "$out/server.log" || return 1
    case "$line" in
      "PAGES_ORIGIN http://127.0.0.1:"*"/") origin="${line#PAGES_ORIGIN }" ;;
      *) return 1 ;;
    esac
  fi
  kill -0 "$server" 2>/dev/null && curl -fs -o /dev/null "$origin"
}
until ready; do
  tries=$((tries + 1))
  if [ $tries -ge 50 ] || ! kill -0 $server 2>/dev/null; then cat "$out/server.log" >&2; exit 2; fi
  sleep 0.2
done
"$bun" "$ticket/site-journey.mjs" "$origin" "$folder" "$1"
result=$?
if grep -Fq "PAGES_RECEIPT_FAULT " "$out/server.log"; then
  grep -F "PAGES_RECEIPT_FAULT " "$out/server.log" >&2
  exit 1
fi
exit "$result"
