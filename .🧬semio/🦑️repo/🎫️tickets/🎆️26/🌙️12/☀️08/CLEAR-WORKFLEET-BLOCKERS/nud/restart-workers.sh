#!/bin/sh
# Writes one directed restart (supervisor-restart.json) into the origin folder of each worker in the store.
# Run on g1-server AFTER IN3 landed REP's install. Sequence = epoch seconds (only grows).
store=/Users/Shared/semio-store/v1/origins
seq=$(date +%s); ms=$((seq*1000))
for o in "$@"; do
  f="$store/$o/supervisor-restart.json"
  printf '{"version":1,"originId":"%s","by":"nud","sequence":%s,"wallMs":%s,"reason":"NUD retry onto current code","drainMs":5000}' "$o" "$seq" "$ms" > "$f.tmp" && mv "$f.tmp" "$f"
done
