#!/bin/sh
# 🗜️ Measures wasm-opt on the note core while holding the shared build lock: sh 🗜️optimise-core.sh <level> <core.wasm> <output.wasm>. The peak memory and time land beside the output as .time.
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; out="$here/../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; child=""
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo note-opt > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo note-opt > "$lock/name"; rm -f "$queue/$turn"; trap '[ -n "$child" ] && kill "$child" 2>/dev/null; rm -rf "$lock"' EXIT
tool="$(find "$HOME/Library/Caches/semio/state/3f08bbea/b/t/m/binaryen/130" -name wasm-opt -type f | head -1)"
BINARYEN_CORES=3 /usr/bin/time -l "$tool" "$2" "$1" --low-memory-unused --strip-debug --strip-producers --enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-extended-const --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext -o "$3" 2>"$3.time" &
child=$!; wait "$child"; code=$?
grep -E 'real|maximum resident|peak' "$3.time"; echo "exit $code; $(stat -f %z "$2") -> $(stat -f %z "$3" 2>/dev/null) bytes"
exit "$code"
