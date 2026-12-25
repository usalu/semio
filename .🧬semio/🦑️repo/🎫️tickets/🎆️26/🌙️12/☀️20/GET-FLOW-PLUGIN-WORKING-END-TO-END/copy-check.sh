#!/bin/sh
# 🔎️ Checks both Flow workspaces of the frozen copy for wasm32-wasip2 and reports every error at once, without linking: copy-check.sh [hub|extensions]
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/site"
for part in ${1:-hub extensions}; do
  case $part in hub) manifest=🌎️hub/Cargo.toml; select="-p semio-hub-flow-component";; *) manifest="✏️s/🔌️plugins/🌊️flow/🧩️extensions/Cargo.toml"; select=$(for n in bim brep dictionary draw list logic math primitive text; do printf -- '-p semio-s-plugin-flow-%s-component ' "$n"; done);; esac
  echo "START $(date '+%H:%M:%S')" > "$L/check-$part.log"
  for round in 1 2 3 4 5; do sh "$here/copy-run.sh" cargo --store=shared --configuration=release --language=en -- check --keep-going --target wasm32-wasip2 --manifest-path "$manifest" $select >> "$L/check-$part.log" 2>&1; code=$?; [ $code = 75 ] || break; sleep 10; done
  echo "EXIT $code $(date '+%H:%M:%S')" >> "$L/check-$part.log"; echo "$part $code"
done
