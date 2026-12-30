#!/bin/sh
# 🧪️ Runs one cargo command on the integration copy while holding the cargo gate, with a 3072 MB reservation: sh check-held.sh <log name> <cargo subcommand and arguments…>
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$here/../.."; child=""; name="$1"; shift; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-2}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap '[ -n "$child" ] && kill "$child"; rm -rf "$lock"' EXIT
cd "$T/../../../../../../.." || exit 1
export LC_ALL=en_US.UTF-8 SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS=3
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}"
export SEMIO_PDF_CORPUS="${SEMIO_PDF_CORPUS:-$PWD/$T/🗑️generated/fixtures/corpus}" SEMIO_REDACTION_OUTPUT="$PWD/$T/🗑️generated/redaction" SEMIO_PDF_PHOTO_OUTPUT="$PWD/$T/🗑️generated/photo-out"
mkdir -p "$SEMIO_REDACTION_OUTPUT" "$SEMIO_PDF_PHOTO_OUTPUT"
copy="$HOME/.l/3f08/w3/c/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml"; command="$1"; shift
repo capacity run --memory=3072 --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$command" --manifest-path "$copy" "$@" > "$log" 2>&1 & child=$!
wait "$child"; code=$?; child=""
grep -aE '^===|^error|^First failure|^NOT RUN|^test result|[.][.][.] FAILED|panicked at|could not compile' "$log" | awk '!seen[$0]++' | head -80
echo "EXIT $code LOG $log"; exit $code
