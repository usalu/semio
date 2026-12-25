#!/bin/sh
# Waits for a quiet, calm hub, then compiles a stage overlay there once. Usage: <stage> <package> <log> (from the repository root).
quiet=0
start=$(date +%s)
while [ "$quiet" -lt 3 ]; do
  [ $(($(date +%s) - start)) -gt 21600 ] && { echo "gave up after 6 h"; exit 3; }
  if ! ps -axo command | grep -Eq '^[^ ]*(rustc |cargo (build|check|test|clippy|nextest)|rustc$)' && python3 -I -c 'import json,sys; s=json.load(open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json",encoding="utf-8")); sys.exit(0 if s["level"]=="calm" and s["host"]["availableMegabytes"]>=14336 else 1)'; then quiet=$((quiet + 1)); else quiet=0; fi
  sleep 60
done
echo "slot taken $(date)"
"$HOME/.local/bin/repo" stage cargo "$1" --language=en -- build -p "$2" > "$3" 2>&1
code=$?
echo "exit $code $(date)"
grep -E '^(error|warning: unused)' "$3" | sort | uniq -c | sort -rn | head -20
tail -15 "$3"
