#!/usr/bin/env bash
# Usage: watch.sh <minutes of compiling>. Waits until the second-wave check compiles, then that long, and prints its fleet use.
log() {
  pid=$(ps -axo pid=,command= | awk '/repo capacity run/ && /r5\// && !/awk/ {print $1; exit}')
  [ -n "$pid" ] && lsof -a -p "$pid" -d 1 -Fn 2>/dev/null | sed -n 's/^n//p'
}
file=""
until [ -n "$file" ] && grep -a -qE '^ +(Compiling|Checking) ' "$file"; do
  sleep 30
  now=$(log)
  [ -n "$now" ] && file=$now
done
echo "compiling since $(date '+%H:%M:%S'), log $file"
sleep $(($1 * 60))
[ -f "$file" ] || file=$(ls -t /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/second-wave-1.txt)
echo "== cargo"
ps -axo command= | grep -E 'cargo.* check .*r5/' | grep -v grep | grep -oE '(-j ?[0-9]+|--jobs[ =][0-9]+|--parallelism=[0-9]+)' | sort | uniq -c
echo "== steps"
grep -a -cE '^ +(Compiling|Checking) ' "$file"
grep -a -iE 'offload|fleet|distribute|refus|remote' "$file" | cut -c1-200 | sed -E 's/[0-9a-f]{8,}/#/g' | sort | uniq -c | sort -rn | head -25
cat /Users/ueli/Documents/semio/.cache/b/r/m/u/offload-fleet-idle.json; echo
tail -4 "$file" | cut -c1-200
