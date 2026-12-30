#!/bin/sh
# 🚧️ Any repository command under the cargo gate, for work that compiles by itself: gate-run.sh <log name> <command…>
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; name="$1"; shift
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never CARGO_BUILD_JOBS=3
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
export SEMIO_PDF_CORPUS="${SEMIO_PDF_CORPUS:-$T/🗑️generated/fixtures/corpus}" SEMIO_REDACTION_OUTPUT="$T/🗑️generated/redaction"
mkdir -p "$SEMIO_REDACTION_OUTPUT" "$T/🗑️generated/cargo"; lock="$T/🗑️generated/cargo/lock"
queue="$T/🗑️generated/cargo/queue"; mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap 'rm -rf "$lock"' EXIT
cd "$T/../../../../../../.." || exit 1
log="$T/🗑️generated/cargo/$name.log"
"$@" >"$log" 2>&1; code=$?
grep -av '"stage":"running"\|implementation-source\|remains active' "$log" | tail -25 | cut -c1-500
echo "EXIT $code LOG $log"; exit $code
