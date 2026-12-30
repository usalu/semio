#!/bin/sh
# 🔐️ Checks every workspace lock with `metadata --locked` while holding the shared cargo lock: sh 🔒️metadata-note-held.sh <log name>
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$here/../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"; name="note-$1"; shift; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap 'rm -rf "$lock"' EXIT
cd "$here/../../../../../../.." || exit 1
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
locks() {
  stale=0
  for manifest in Cargo.toml "🧰️framework/Cargo.toml" "🌎️hub/Cargo.toml" "✏️s/Cargo.toml" "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml"; do
    echo "=== $manifest"; repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>"$log.err" || { stale=1; grep -a "error\|Caused\|lock" "$log.err" | tail -6; }
  done
  rm -f "$log.err"; return "$stale"
}
locks >"$log" 2>&1; code=$?; cat "$log" | cut -c1-400; echo "EXIT $code LOG $log"; exit $code
