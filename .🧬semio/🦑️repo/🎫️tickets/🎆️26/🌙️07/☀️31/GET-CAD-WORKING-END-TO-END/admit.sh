#!/bin/sh
# 🛂️ The only way this ticket runs anything heavy: one heavy command and one small one (at most 1536 MB) at a time on this host (two locks), admitted by `repo capacity run` with a measured reservation, then watched; the whole tree is ended when the kernel reports critical pressure or less than the floor stays available.
# Usage: admit.sh <megabytes> <cores> <command> [args...]
# @see repo capacity run --help
set -u
mb=$1; cores=$2; shift 2
[ -e /Users/ueli/t/cad-HOLD ] && [ "${CAD_HOLD_OVERRIDE:-}" != coordinator ] && { echo "HOLD: /Users/ueli/t/cad-HOLD exists" >&2; exit 75; }
if [ "$mb" -le 1536 ]; then lock=/Users/ueli/t/cad-light.lock; else lock=/Users/ueli/t/cad-heavy.lock; fi; floor=${CAD_FLOOR_MB:-2048}; i=0
if [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-heavy.lock/token 2>/dev/null)" ] || [ "${CAD_ADMITTED:-}" = "$(cat /Users/ueli/t/cad-light.lock/token 2>/dev/null)" ] && [ -n "${CAD_ADMITTED:-}" ]; then exec "$@"; fi
until mkdir "$lock" 2>/dev/null; do
  p=$(cat "$lock/pid" 2>/dev/null || true); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && { rm -rf "$lock"; continue; }
  i=$((i+1)); [ $i -gt 720 ] && { echo "admit: waited 2 h for the heavy lock held by ${p:-?}" >&2; exit 75; }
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
  if [ "$level" -ge 4 ] || [ "$avail" -lt "$floor" ] || [ $used -gt $((mb*3/2)) ] || [ $used -gt 6144 ]; then bad=$((bad+1)); else bad=0; fi
  if [ $bad -ge 2 ]; then echo "admit: ended: available ${avail} MB, pressure level $level, tree ${used} MB of ${mb} MB granted" >&2; kill $(tree $child) 2>/dev/null; sleep 3; kill -9 $(tree $child) 2>/dev/null; printf '{"at":"%s","ended":"memory","available":%s,"level":%s,"treeMb":%s,"grantMb":%s,"command":"%s"}\n' "$(date +%FT%T)" "$avail" "$level" "$used" "$mb" "$(printf %s "$*" | cut -c1-120 | tr -d '"\\' | tr '\n' ' ')" >> "$log"; exit 137; fi
done
wait $child; code=$?
printf '{"at":"%s","exit":%s,"peakTreeMb":%s,"grantMb":%s,"command":"%s"}\n' "$(date +%FT%T)" "$code" "$peak" "$mb" "$(printf %s "$*" | cut -c1-120 | tr -d '"\\' | tr '\n' ' ')" >> "$log"
exit $code
