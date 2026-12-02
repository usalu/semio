#!/bin/sh
# 🛂️ The only way this ticket runs anything heavy: admission is `repo capacity run` alone (no ticket lock is held while it waits; each run gets its own record under /Users/ueli/t/cad-runs). Former lanes: one heavy command (a second one only while available memory covers its grant, the floor and 3 GB) and one small one (at most 1536 MB; a second small one while available memory covers it, the floor and 1 GB) at a time on this host (two locks), admitted by `repo capacity run` with a measured reservation, then watched; the whole tree is ended when the kernel reports critical pressure or less than the floor stays available.
# Usage: admit.sh <megabytes> <cores> <command> [args...]
# @see repo capacity run --help
set -u
mb=$1; cores=$2; shift 2
[ -e /Users/ueli/t/cad-HOLD ] && [ "${CAD_HOLD_OVERRIDE:-}" != coordinator ] && { echo "HOLD: /Users/ueli/t/cad-HOLD exists" >&2; exit 75; }
mkdir -p /Users/ueli/t/cad-runs; lock=/Users/ueli/t/cad-runs/$$.lock; floor=${CAD_FLOOR_MB:-2048}; i=0
if [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-heavy.lock/token 2>/dev/null)" ] || [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-heavy2.lock/token 2>/dev/null)" ] || [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-light2.lock/token 2>/dev/null)" ] || [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-light.lock/token 2>/dev/null)" ] && [ -n "${CAD_ADMITTED:-}" ]; then exec /Users/ueli/.local/bin/repo capacity run --lang=en --memory="$mb" --cpu="$cores" -- "$@"; fi
availmb() { echo $(( $(vm_stat | awk '/Pages free|Pages inactive|Pages purgeable|Pages speculative/{gsub("\\.","",$NF);s+=$NF}END{print s}') * $(sysctl -n hw.pagesize) / 1048576 )); }
second=/Users/ueli/t/cad-heavy2.lock
for l in /Users/ueli/t/cad-heavy.lock "$second" /Users/ueli/t/cad-light2.lock; do q=$(cat "$l/pid" 2>/dev/null || true); [ -n "$q" ] && ! kill -0 "$q" 2>/dev/null && rm -rf "$l"; done
until mkdir "$lock" 2>/dev/null; do
  if [ "$mb" -le 1536 ] && [ "$lock" != /Users/ueli/t/cad-light2.lock ] && [ "$(availmb)" -gt $((mb + floor + 1024)) ] && mkdir /Users/ueli/t/cad-light2.lock 2>/dev/null; then lock=/Users/ueli/t/cad-light2.lock; break; fi
  if [ "$lock" != "$second" ] && [ "$mb" -gt 1536 ] && [ "$(availmb)" -gt $((mb + floor + 3072)) ] && mkdir "$second" 2>/dev/null; then lock=$second; break; fi
  p=$(cat "$lock/pid" 2>/dev/null || true); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && { rm -rf "$lock"; continue; }
  i=$((i+1)); [ $i -gt 2160 ] && { echo "admit: waited 6 h for the heavy lock held by ${p:-?}" >&2; exit 75; }
  [ $((i%12)) -eq 1 ] && echo "admit: waiting for the heavy lock held by ${p:-?}" >&2; sleep 10
done
token="$$-$(date +%s)"; echo $$ > "$lock/pid"; echo "$token" > "$lock/token"; printf '%s\n' "$*" | cut -c1-200 > "$lock/command"
tree() { for c in $(pgrep -P "$1"); do tree "$c"; done; echo "$1"; }
CAD_ADMITTED=$token CARGO_BUILD_JOBS=$cores RAYON_NUM_THREADS=$cores perl -e 'setpgrp(0,0); exec @ARGV' /Users/ueli/.local/bin/repo capacity run --lang=en --memory="$mb" --cpu="$cores" -- "$@" &
child=$!
finish() { kill $(tree $child) 2>/dev/null; rm -rf "$lock"; }
trap 'finish; exit 130' INT TERM; trap 'rm -rf "$lock"' EXIT
bad=0; peak=0; log=${CAD_ADMIT_LOG:-/Users/ueli/t/cad-bin/admit.jsonl}
while kill -0 $child 2>/dev/null; do
  sleep 3
  pages=$(vm_stat | awk '/Pages free|Pages inactive|Pages purgeable|Pages speculative/{gsub("\\.","",$NF);s+=$NF}END{print s}')
  size=$(sysctl -n hw.pagesize); avail=$((pages*size/1048576)); level=$(sysctl -n kern.memorystatus_vm_pressure_level)
  used=0; for q in $(tree $child); do k=$(ps -p "$q" -o rss= 2>/dev/null || echo 0); used=$((used+${k:-0}/1024)); done; [ $used -gt $peak ] && peak=$used
  if [ "$level" -ge 4 ] || [ "$avail" -lt "$floor" ] || [ $used -gt $((mb*${CAD_OVER_PCT:-150}/100)) ] || [ $used -gt ${CAD_CAP_MB:-6144} ]; then bad=$((bad+1)); else bad=0; fi
  if [ $bad -ge 2 ]; then echo "admit: ended: available ${avail} MB, pressure level $level, tree ${used} MB of ${mb} MB granted" >&2; kill $(tree $child) 2>/dev/null; sleep 3; kill -9 $(tree $child) 2>/dev/null; printf '{"at":"%s","ended":"memory","available":%s,"level":%s,"treeMb":%s,"grantMb":%s,"command":"%s"}\n' "$(date +%FT%T)" "$avail" "$level" "$used" "$mb" "$(printf %s "$*" | cut -c1-120 | tr -d '"\\' | tr '\n' ' ')" >> "$log"; exit 137; fi
done
wait $child; code=$?
printf '{"at":"%s","exit":%s,"peakTreeMb":%s,"grantMb":%s,"command":"%s"}\n' "$(date +%FT%T)" "$code" "$peak" "$mb" "$(printf %s "$*" | cut -c1-120 | tr -d '"\\' | tr '\n' ' ')" >> "$log"
exit $code
