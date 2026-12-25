#!/bin/sh
# 🌐️ Serves a site folder as plain files and runs the live journeys against it. Usage (repo root): sh <this file> [folder] [journeys, e.g. 1,4,9]
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun="$(command -v bun || ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
folder="$HOME/Documents/3d-to-2d.semio-tech.com"
case "$1" in */*|.) folder="$(cd "$1" && pwd)" || exit 2; shift ;; esac
[ -f "$folder/index.html" ] || { echo "$folder holds no index.html: there is no site to test" >&2; exit 2; }
port="${SEMIO_SITE_PORT:-60365}"
out="$ticket/🗑️generated/site-journey"
if curl -s -o /dev/null "http://127.0.0.1:$port/"; then echo "port $port is already in use: set SEMIO_SITE_PORT" >&2; exit 2; fi
mkdir -p "$out"
"$bun" "$ticket/../../☀️06/REMODEL-PLUGIN-END-TO-END/📜️pages-server.mjs" "$folder" "$port" > "$out/server.log" 2>&1 &
server=$!
trap 'kill $server 2>/dev/null' EXIT INT TERM
tries=0
until curl -fs -o /dev/null "http://127.0.0.1:$port/"; do
  tries=$((tries + 1))
  if [ $tries -ge 50 ] || ! kill -0 $server 2>/dev/null; then cat "$out/server.log" >&2; exit 2; fi
  sleep 0.2
done
"$bun" "$ticket/site-journey.mjs" "http://127.0.0.1:$port/" "$folder" "$1"
