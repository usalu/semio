#!/bin/sh
# 🚦️ Runs one browser journey or probe at a time on this host: takes the browser turn, runs the command, always releases it.
# Usage: browser-turn.sh <command> [args...]
lock=/Users/ueli/t/cad-browser.turn; i=0
until mkdir "$lock" 2>/dev/null; do
  p=$(cat "$lock/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -rf "$lock" && continue
  i=$((i+1)); [ $i -gt 240 ] && { echo "browser turn not free after 40 min" >&2; exit 75; }; sleep 10
done
echo $$ > "$lock/pid"; trap 'rm -rf "$lock"' EXIT; trap 'exit 130' INT TERM
sh "$(dirname "$0")/admit.sh" 3072 2 "$@"
