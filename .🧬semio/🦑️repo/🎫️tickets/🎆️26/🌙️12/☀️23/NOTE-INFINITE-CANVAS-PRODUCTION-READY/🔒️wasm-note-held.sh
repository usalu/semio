#!/bin/sh
# 🧱️ Links the note guest component from the live tree while holding the shared cargo lock: sh 🔒️wasm-note-held.sh <log name>. Paths stay the same between runs, so a second build only compiles what changed. The artifact list lands in 🗑️generated/wasm/capture.json.
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; child=""; T="$here/../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"; name="note-$1"; shift; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap '[ -n "$child" ] && kill "$child"; rm -rf "$lock"' EXIT
cd "$here/../../../../../../.." || exit 1
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
locks() {
  stale=0
  for manifest in Cargo.toml "🧰️framework/Cargo.toml" "🌎️hub/Cargo.toml" "✏️s/Cargo.toml" "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml"; do
    echo "=== $manifest"; repo cargo --store=shared --configuration=prototype -- metadata --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>"$log.err" || { echo "refresh $manifest"; repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$manifest" >/dev/null 2>"$log.err"; } || { stale=1; grep -a "error\|Caused\|lock" "$log.err" | tail -6; }
  done
  rm -f "$log.err"; return "$stale"
}
locks >"$log" 2>&1 || { cat "$log" | cut -c1-400; echo "EXIT 1 stale lock LOG $log"; exit 1; }
df -h "$HOME" | tail -1
mkdir -p "$here/🗑️generated/wasm"; capture="$here/🗑️generated/wasm/capture.json"; rm -f "$capture"
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION="$(grep -o '"featureUnification": *"[a-z]*"' -r "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build" --include='*.json' -h | head -1 | sed 's/.*"\([a-z]*\)"$/\1/')"
echo "feature unification: $CARGO_RESOLVER_FEATURE_UNIFICATION"
store="$HOME/Library/Caches/semio/state/3f08bbea/b/r/m"; lane="$store/u/l/p1a359"; keep="$store/note-lane-keep"
if [ -d "$keep/wasm32-wasip2" ] && ! grep -q 'semio-hub-note-component' "$lane/lane.json" 2>/dev/null; then
  if [ -d "$lane" ]; then other="$store/u/l/p$(date +%s | tail -c 6)"; mv "$lane" "$other" && sed -i '' "s/\"id\":\"p1a359\"/\"id\":\"${other##*/}\"/" "$other/lane.json"; echo "moved the other lane to ${other##*/}"; fi
  cp -cRp "$keep" "$lane"; echo "restored the kept note lane"
fi
[ -f "$lane/lane.json" ] && sed -i '' "s/\"usedMs\":[0-9]*/\"usedMs\":$(date +%s)000/" "$lane/lane.json"
attempt=0
while :; do
  attempt=$((attempt + 1)); rm -f "$capture"
  repo capacity run --memory="${NOTE_BUILD_MEGABYTES:-5120}" --cpu=3 --jobs=3 -- repo cargo --store=shared --configuration=prototype --parallelism=3 --capture="$capture" -- build --manifest-path "🌎️hub/Cargo.toml" -p semio-hub-note-component --lib --target wasm32-wasip2 --keep-going > "$log" 2>&1 & child=$!
  wait "$child"; code=$?; child=""
  [ "$code" = 0 ] && break
  [ "$attempt" -lt 5 ] && grep -aq 'admission-tempfail' "$log" && ! grep -aqE '^error\[E[0-9]+\]|due to [0-9]+ previous error' "$log" || break
  echo "attempt $attempt ended on temporary memory refusals only, running again"
done
if [ "$code" = 0 ] && grep -q 'semio-hub-note-component' "$lane/lane.json"; then rm -rf "$keep"; cp -cRp "$lane" "$keep"; fi
grep -aE '^(error|warning: unused)|^ *--> |could not compile|Finished|cores granted|^First failure' "$log" | grep -A1 -E '^error|could not|Finished|cores|First' | head -80 | cut -c1-300; echo "EXIT $code LOG $log"; exit $code
