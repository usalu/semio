#!/bin/sh
# 🧷️ Keeps what the native driver deletes at the end of a run: the end of every compiler log (driver-logs/) and the compiler errors (driver-errors.txt), both in 🗑️generated/site: keep-driver-errors.sh
here=$(cd "$(dirname "$0")" && pwd -P); out="$here/🗑️generated/site"; runs=/Users/ueli/.l/1bb3/x/p-fb6e48d8/m/components/runs; mkdir -p "$out/driver-logs"; last=""; n=0
while sleep 2; do
  for log in "$runs"/*/l/cargo-*.log; do [ -f "$log" ] || continue; run=${log#"$runs"/}; tail -c 300000 "$log" > "$out/driver-logs/.next" 2>/dev/null && [ -s "$out/driver-logs/.next" ] && mv "$out/driver-logs/.next" "$out/driver-logs/${run%%/*}-${log##*/}"; done
  n=$((n+1)); [ $((n % 8)) = 0 ] || continue
  text=$(python3 -I "$here/driver-errors.py" 16 2>/dev/null); [ -n "$text" ] && [ "$text" != "$last" ] && { printf '=== %s\n%s\n' "$(date '+%H:%M:%S')" "$text" > "$out/driver-errors.txt"; last=$text; }
done
