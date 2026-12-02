#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
generated="$here/🗑️generated"
build_pid=$1
old_digest=$2
build_log=${3:-"$generated/hub-frozen-cargo-build.log"}
while ps -ww -p "$build_pid" -o command= | rg -q 'repo cargo .*rustc .*semio-hub-cad-component'; do sleep 10; done
rg -Fxq 'repo cargo exit 0' "$build_log"
jq -nRe 'reduce inputs as $line (false; (try ($line | fromjson) catch {}) as $row | if $row.reason == "build-finished" then $row.success else . end)' "$build_log" >/dev/null
artifact=$(jq -nRr 'inputs | fromjson? | select(.reason == "compiler-artifact" and .target.name == "semio_hub_cad_component") | .filenames[] | select(endswith("/semio_hub_cad_component.wasm"))' "$build_log" | tail -1)
test -s "$artifact"
digest=$(shasum -a 256 "$artifact" | cut -d ' ' -f 1)
test "$digest" != "$old_digest"
directory="$generated/native-wasm"
mkdir -p "$directory"
cp "$artifact" "$directory/semio_hub_cad_component.wasm"
printf 'exported semio_hub_cad_component.wasm %s (%s bytes)\n' "$digest" "$(wc -c < "$artifact")" > "$generated/hub-frozen-export.log"
exec sh "$here/stage-warmed-cad.sh" 0 "$generated/hub-frozen-export.log" "$old_digest" --split
