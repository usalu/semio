#!/bin/sh
# 🧫️ Runs native-models' local packing path with a stub Cargo and a stub descriptor emitter: a failed emitter keeps the linked component (the plugin's own units go before the description), the retry only describes and packs it, verifies it and then deletes it. sh test-packing.sh [native-models script]
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
S="$PWD/.cache/native-mcp/packing-test"; rm -rf "$S"; mkdir -p "$S"
C="$PWD/.cache/native-mcp/src"
export STUB="$S" STUB_BUN="$B" STUB_SCRIPT="$PWD/$T/stub-descriptor.mjs" STUB_MANIFEST="$C/🌎️hub/🧩️compositions/🗒️note/🧩️component/📦️packages/🦀️rust/Cargo.toml"
export STUB_DESCRIPTORS="$C/$(python3 -c "import json,os;print(os.path.dirname(next(r['descriptor'] for r in json.load(open('$T/editor-roster.json'))['artifactKinds'] if r['owningPlugin']=='note')))")"
cp "$STUB_DESCRIPTORS/🔣️.json" "$STUB_DESCRIPTORS/🛂️.descriptor.semio" "$S/"
live="$PWD/${STUB_DESCRIPTORS#$C/}"; mkdir -p "$S/live"; cp "$live/🔣️.json" "$live/🛂️.descriptor.semio" "$S/live/"
restore() { cp "$S/🔣️.json" "$S/🛂️.descriptor.semio" "$STUB_DESCRIPTORS/"; cp "$S/live/🔣️.json" "$S/live/🛂️.descriptor.semio" "$live/"; }
trap restore EXIT
cat > "$S/cargo.sh" <<'STUB_CARGO'
#!/bin/bash
image="$STUB/build/t/wasm32-wasip2/prototype/note.wasm"
case " $* " in
  *" --bin semio-plugin-describe "*)
    mkdir -p "$STUB/build/t/prototype"
    cat > "$STUB/build/t/prototype/semio-plugin-describe" <<'STUB_EMITTER'
#!/bin/sh
[ ! -e "$STUB/fail" ] || { echo "stub emitter failure" >&2; exit 7; }
exec "$STUB_BUN" "$STUB_SCRIPT" "$STUB_DESCRIPTORS" "$4"
STUB_EMITTER
    chmod +x "$STUB/build/t/prototype/semio-plugin-describe";;
  *) [ -z "$NATIVE_WRAPPER" ] || exit 1
    mkdir -p "$(dirname "$image")" "$STUB/build/b/wasm32-wasip2/prototype/build/semio-hub-note-component/x"; printf component > "$image"
    printf '{"reason":"compiler-artifact","manifest_path":"%s","filenames":["%s"]}\n' "$STUB_MANIFEST" "$image";;
esac
STUB_CARGO
export NATIVE_FIRST=1 MODEL_OUT="$S/out" MODEL_BUILD="$S/build" MODEL_LOCAL="$S/local" MODEL_CARGO="$S/cargo.sh" MODEL_MEMORY=256 MODEL_JOBS=1 MODEL_FLOOR_GIB=1
image="$S/build/t/wasm32-wasip2/prototype/note.wasm"; built="$S/build/b/wasm32-wasip2/prototype/build/semio-hub-note-component"
fail() { echo "FAIL: $*"; exit 1; }
: > "$S/fail"
"$B" "${1:-$T/native-models.mjs}" local note > "$S/first.log" 2>&1 && fail "a failed emitter ran through"
[ -e "$image" ] || fail "the component was deleted although its model is not packed"
rm "$S/fail"
"$B" "${1:-$T/native-models.mjs}" local note > "$S/second.log" 2>&1 || { tail -20 "$S/second.log"; fail "the retry did not pack"; }
grep -q "only the description is left" "$S/second.log" || fail "the retry built again"
ls "$S/local/note"/*/component-models/*/*/📦️component.wasm "$S/local/location.local-test.json" > /dev/null 2>&1 || find "$S/local" -name '📦️component.wasm' | grep -q . || fail "no packed component"
[ ! -e "$image" ] && [ ! -d "$built" ] || fail "the packed component's intermediates remain"
echo "PASS: failed emitter keeps the component, retry only describes, packs, verifies and prunes"
restore; trap - EXIT; rm -rf "$S"
