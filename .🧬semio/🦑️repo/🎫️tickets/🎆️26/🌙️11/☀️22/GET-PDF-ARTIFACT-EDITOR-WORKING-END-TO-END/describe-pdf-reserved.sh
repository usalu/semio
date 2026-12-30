#!/bin/sh
# 🧾️ Describes stdio and stdio-pdf while holding the cargo gate, with memory and jobs reserved up front: describe-pdf-reserved.sh <log name> [component flags…]
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; name="$1"; shift; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-0}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap 'rm -rf "$lock"' EXIT
cd "$T/../../../../../../.." || exit 1
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
repo capacity run --memory="${DESCRIBE_MEMORY:-3072}" --cpu=2 --jobs=2 -- repo components describe stdio stdio-pdf --profile prototype "$@" > "$log" 2>&1; code=$?
grep -av 'remains active\|"stage":"running"\|^\[phase\]' "$log" | tail -25 | cut -c1-600; echo "EXIT $code LOG $log"; exit $code
