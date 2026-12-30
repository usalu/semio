#!/bin/sh
# 🧾️ Builds the note guest component while holding the shared cargo lock; the memory is reserved up front, because the job count of a component build is fixed when it starts: sh 🔒️describe-note-held.sh <log name> [component flags…]
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; T="$here/../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"; name="note-$1"; shift; out="$T/🗑️generated/cargo"; lock="$out/lock"; queue="$out/queue"; log="$out/$name.log"
mkdir -p "$queue"; turn="${CARGO_GATE_PRIORITY:-5}-$(date +%s)-$$"; echo "$name" > "$queue/$turn"
trap 'rm -f "$queue/$turn"' EXIT; trap 'exit 143' INT TERM
while :; do
  for waiting in "$queue"/*; do kill -0 "${waiting##*-}" 2>/dev/null || rm -f "$waiting"; done
  holder="$(cat "$lock/pid" 2>/dev/null || true)"; if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then rm -rf "$lock"; fi
  first="$(ls "$queue" | sort | head -1)"; if [ "$first" = "$turn" ] && mkdir "$lock" 2>/dev/null; then break; fi
  sleep 2
done
echo $$ > "$lock/pid"; echo "$name" > "$lock/name"; rm -f "$queue/$turn"; trap 'pkill -TERM -f "components describe note"; rm -rf "$lock"' EXIT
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
df -h "$HOME/.l/3f08/x/p-16c1dec9/m" | tail -1
lanes="$HOME/.l/3f08/x/p-16c1dec9/m/u/l"; source="$lanes/${NOTE_SEED_LANE:-p98e703}"
build() { repo capacity run --memory="${NOTE_BUILD_MEGABYTES:-5120}" --cpu=3 --jobs=3 -- repo components describe note --profile "${NOTE_BUILD_PROFILE:-prototype}" --facet browser "$@"; }
note_lane() { grep -l 'semio-hub-note' "$lanes"/p*/lane.json 2>/dev/null | head -1 | xargs -I{} dirname {}; }
seed() {
  lane="$1"; touch "$lane.seeding"
  for part in m prototype wasm32-wasip2; do rm -rf "${lane:?}/$part"; cp -cRp "$source/$part" "$lane/$part" || return 1; done
  cp -cp "$source/semio-snapshot-root.json" "$lane/semio-snapshot-root.json" && mv "$lane.seeding" "$lanes/../${lane##*/}.seeded"
}
build "$@" > "$log" 2>&1 & child=$!
while kill -0 "$child" 2>/dev/null; do
  lane="$(note_lane)"
  if [ -n "$lane" ] && [ -d "$source/wasm32-wasip2" ] && [ ! -e "$lanes/../${lane##*/}.seeded" ]; then
    pkill -TERM -f 'components describe note'; wait "$child" 2>/dev/null; while pgrep -f 'components describe note' >/dev/null; do sleep 1; done
    seed "$lane" && echo "seeded ${lane##*/} from ${source##*/}" || { echo "seeding failed, building cold"; rm -f "$lane.seeding"; touch "$lanes/../${lane##*/}.seeded"; }
    build "$@" > "$log" 2>&1 & child=$!
  fi
  sleep 2
done
wait "$child"; code=$?
grep -av 'remains active\|"stage":"running"\|^\[phase\]' "$log" | tail -25 | cut -c1-600; echo "EXIT $code LOG $log"; exit $code
