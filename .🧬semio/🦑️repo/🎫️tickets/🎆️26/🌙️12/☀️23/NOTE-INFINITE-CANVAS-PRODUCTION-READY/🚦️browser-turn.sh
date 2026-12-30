#!/bin/sh
# 🚦️ Runs one browser command at a time across all lanes: sh 🚦️browser-turn.sh <priority 0-9> <lane> <command …>. Lower priority goes first; the turn ends with the command.
lock="$HOME/Library/Caches/semio/note-browser-turn"; queue="$lock.queue"; child=""
mkdir -p "$queue"; turn="$1-$(date +%s)-$$"; echo "$2" > "$queue/$turn"; lane="$2"; shift 2
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do [ -e "$waiting" ] && ! kill -0 "${waiting##*-}" 2>/dev/null && rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null && rm -rf "$lock"
  [ "$(ls "$queue" | sort | head -1)" = "$turn" ] && mkdir "$lock" 2>/dev/null && break
  sleep 1
done
echo $$ > "$lock/pid"; echo "$lane since $(date +%T)" > "$lock/name"; rm -f "$queue/$turn"
trap '[ -n "$child" ] && kill "$child" 2>/dev/null; rm -rf "$lock"' EXIT
"$@" & child=$!; wait "$child"; code=$?; child=""; exit "$code"
