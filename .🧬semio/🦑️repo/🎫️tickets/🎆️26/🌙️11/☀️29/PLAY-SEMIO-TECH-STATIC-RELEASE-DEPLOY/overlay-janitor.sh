#!/bin/sh
# 🧹 Removes orphan overlay bases below ~/.l every interval: a base that belongs to no live checkout root (this checkout, a live `.cache/s` snapshot), holds no open file and was untouched for 15 minutes.
# Usage: sh overlay-janitor.sh <repo-root> <log-file> [interval-seconds]
set -u
ROOT=$1
LOG=$2
INTERVAL=${3:-600}
while :; do
  live=" $(printf %s "$ROOT" | shasum -a 256 | cut -c1-4) $(for r in "$ROOT"/.cache/s/*/; do [ -d "$r" ] && printf %s "${r%/}" | shasum -a 256 | cut -c1-4; done | tr '\n' ' ') "
  open=" $(lsof -n 2>/dev/null | awk '{print $NF}' | grep "^$HOME/.l/" | cut -d/ -f5 | sort -u | tr '\n' ' ') "
  now=$(date +%s); removed=0
  for h in $(ls "$HOME/.l" 2>/dev/null); do
    echo "$h" | grep -qE '^[0-9a-f]{4}$' || continue
    case "$live$open" in *" $h "*) continue;; esac
    [ $((now - $(stat -f %m "$HOME/.l/$h"))) -lt 900 ] && continue
    rm -rf "$HOME/.l/$h" && removed=$((removed + 1))
  done
  echo "$(date +%FT%T) removed=$removed free=$(df -h "$HOME" | tail -1 | awk '{print $4}')" >> "$LOG"
  sleep "$INTERVAL"
done
