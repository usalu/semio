#!/bin/sh
# 🧪️ Runs TypeScript tests, one process per file; suites importing vitest run under Vitest (bun test lacks parts of vi and blocks on pending rejects): ts-tests.sh <log-name> <file>... or a list on standard input
[ -n "$1" ] || { echo "ts-tests.sh <log-name> <file>..." >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2
out="$here/🗑️generated/ts/$1"; shift; mkdir -p "$out"; rm -f "$out"/*
n=0
run() { n=$((n+1)); log="$out/$n.log"; echo "FILE $1" > "$log"; if grep -qE "from [\"']vitest[\"']" "$1"; then sh "$here/vitest-one.sh" "$1" >> "$log" 2>&1; rc=$?; t=$(grep -E '^ *Tests ' "$log" | tail -1); p=$(echo "$t" | grep -oE '[0-9]+ passed' | tr -dc 0-9); f=$(echo "$t" | grep -oE '[0-9]+ failed' | tr -dc 0-9); [ $rc = 0 ] || f=${f:-none}; echo "$n pass=${p:-none} fail=${f:-0} $1"; return; fi
 python3 -I "$here/bounded.py" 150 repo tools exec --light bun -- test --timeout 60000 --preload "$here/ts-dom.ts" "./$1" >> "$log" 2>&1
 p=$(grep -E '^ *[0-9]+ pass' "$log" | tail -1 | tr -dc 0-9); f=$(grep -E '^ *[0-9]+ fail' "$log" | tail -1 | tr -dc 0-9); echo "$n pass=${p:-none} fail=${f:-none} $1"; }
if [ $# -gt 0 ]; then for f in "$@"; do run "$f"; done; else while IFS= read -r f; do run "$f"; done; fi
