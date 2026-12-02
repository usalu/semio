#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
generated="$here/🗑️generated"
if [ "${1:-}" = --after-genesis-read ]; then
  lease_pid=$2
  editing_pid=$3
  old_digest=$4
  while ps -ww -p "$lease_pid" -o command= | rg -q 'link-probe\.sh private-genesis-read-current'; do sleep 10; done
  rg -q '^cargo exit 0$' "$generated/link-private-genesis-read-current.txt"
  rg -q '^test private_genesis_read_returns_only_to_its_original_untouched_store \.\.\. ok$' "$generated/link-private-genesis-read-current.log"
  build_log="$generated/hub-rebuild-genesis-only.log"
  CAD_OVER_PCT=145 CAD_CAP_MB=4454 WASM_MB=3072 WASM_JOBS=1 WASM_LINK_JOBS=1 ONLY_HUB=1 \
    sh "$here/native-wasm-build.sh" > "$build_log" 2>&1
  while ps -ww -p "$editing_pid" -o command= | rg -q 'browser-followup\.sh --granted .* editing'; do sleep 10; done
  exec sh "$here/stage-warmed-cad.sh" 0 "$build_log" "$old_digest" --split
fi
if [ "${1:-}" = --after-history ]; then
  history_pid=$2
  old_digest=$3
  while kill -0 "$history_pid" 2>/dev/null; do
    ps -p "$history_pid" -o command= | rg -q 'cad-history-(page-diagnostic|compact)' || exit 2
    sleep 10
  done
  CAD_OVER_PCT=145 CAD_CAP_MB=4454 WASM_MB=3072 WASM_JOBS=1 WASM_LINK_JOBS=1 ONLY_HUB=1 \
    sh "$here/native-wasm-build.sh" > "$generated/hub-editor-import-rebuild-after-history.log" 2>&1
  exec sh "$here/stage-warmed-cad.sh" 0 "$generated/hub-editor-import-rebuild-after-history.log" "$old_digest"
fi
build_pid=$1
build_log=$2
old_digest=$3
while [ "$build_pid" != 0 ] && kill -0 "$build_pid" 2>/dev/null; do
  ps -p "$build_pid" -o command= | rg -q 'native-wasm-build\.sh$' || exit 2
  sleep 10
done
rg -q '^exported semio_hub_cad_component\.wasm' "$build_log"
wasm="$generated/native-wasm/semio_hub_cad_component.wasm"
digest=$(shasum -a 256 "$wasm" | cut -d ' ' -f 1)
test "$digest" != "$old_digest"
while ps -axww -o command= | rg -q "^(/bin/)?sh .*browser-followup\\.sh --granted $old_digest editing$"; do sleep 10; done
if [ "${4:-}" = --split ]; then exec sh "$here/stage-all.sh" --split; fi
exec sh "$here/stage-all.sh"
