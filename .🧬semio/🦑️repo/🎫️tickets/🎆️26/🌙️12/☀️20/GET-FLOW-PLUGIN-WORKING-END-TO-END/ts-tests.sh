#!/bin/sh
# 🧪️ Runs TypeScript tests directly, one process per file: ts-tests.sh <log-name> <file>... or a list on standard input
[ -n "$1" ] || { echo "ts-tests.sh <log-name> <file>..." >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2
out="$here/🗑️generated/ts/$1"; shift; mkdir -p "$out"; rm -f "$out"/*
n=0
bounded() { python3 -I -c 'import os, signal, subprocess, sys
child = subprocess.Popen(sys.argv[1:], start_new_session=True)
try: sys.exit(child.wait(150))
except subprocess.TimeoutExpired: print(" 1 fail\n(stopped at the time limit)", flush=True)
finally:
    try: os.killpg(child.pid, signal.SIGKILL)
    except ProcessLookupError: pass' "$@"; }
run() { n=$((n+1)); log="$out/$n.log"; echo "FILE $1" > "$log"; bounded repo tools exec --light bun -- test --timeout 60000 --preload "$here/ts-dom.ts" "./$1" >> "$log" 2>&1
 p=$(grep -E '^ *[0-9]+ pass' "$log" | tail -1 | tr -dc 0-9); f=$(grep -E '^ *[0-9]+ fail' "$log" | tail -1 | tr -dc 0-9); echo "$n pass=${p:-none} fail=${f:-none} $1"; }
if [ $# -gt 0 ]; then for f in "$@"; do run "$f"; done; else while IFS= read -r f; do run "$f"; done; fi
