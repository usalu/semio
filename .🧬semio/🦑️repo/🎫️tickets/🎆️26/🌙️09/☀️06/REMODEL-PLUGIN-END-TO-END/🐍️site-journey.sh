#!/bin/sh
# 🧭️ Runs the live journey against the finished site folder, served as plain files. Usage (repo root): sh <this file> [folder]
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
out="$ticket/🗑️generated/live-journey/site"
rm -rf "$out"; mkdir -p "$out"
"$bun" "$ticket/📜️pages-server.mjs" "${1:-$HOME/Documents/remodel.semio-tech.com}" 60355 > "$out/server.log" 2>&1 &
server=$!
trap 'kill $server' EXIT
sleep 1
go() { name="$1"; steps="$2"; shift 2; "$bun" "$ticket/🧪️remodel-live-journey/📜️journey.mjs" --url http://127.0.0.1:60355/ --keep-server --steps "$steps" --out "$out/$name" "$@" > "$out/$name.log" 2>&1; echo "== $name $(date +%T)"; grep -E '^(PASSED|FAILED|SKIPPED)' "$out/$name.log" | cut -c1-400; }
go large import-large
go import import
go toggle import-toggle
go run run,results,model-window,undo-redo,export-mesh,document --panels tasks,tool-runs
go video video
go rest sizes,unusable,viewer,german
sort "$out/server.log" | uniq -c | sort -rn | head -10
