#!/bin/sh
# 🚀️ Builds and serves the PDF pane while holding the cargo gate until the pane answers: launch-pdf-held.sh [live | source cut] [emitter pin]
export SEMIO_REPO_SELF_REINSTALL=off
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$T/🗑️generated/pdf-launch-held.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-0}-$(date +%s)-$$"; echo launch > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo launch > "$lock/name"; rm -f "$queue/$turn"; trap 'rm -rf "$lock"' EXIT
sh "$T/launch-pdf-cut.sh" "$@" > "$log" 2>&1 & child=$!
trap 'kill "$child" 2>/dev/null; wait "$child"; exit 143' INT TERM
while kill -0 "$child" 2>/dev/null; do
  url="$(grep -aoE 'http://127\.0\.0\.1:[0-9]+/' "$log" | tail -1)"
  if [ -n "$url" ] && curl -fs -m 5 -o /dev/null "$url"; then echo "SERVED $url"; rm -rf "$lock"; trap - EXIT; wait "$child"; echo "ENDED $?"; exit; fi
  sleep 5
done
wait "$child"; code=$?; grep -av 'remains active\|"stage":"running"' "$log" | tail -30 | cut -c1-600; echo "LAUNCH FAILED $code"; exit "$code"
