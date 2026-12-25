#!/bin/sh
# 🧩️ Compiles the Forms component for wasm32-wasip2 and refreshes the hub lock right before: component-build.sh <log-name> [prototype|release] [parallelism]
here=$(cd "$(dirname "$0")" && pwd); cd "$here/../../../../../../.." || exit 2
export SEMIO_REMOTE_CACHE_UPLOAD=false; log="$here/🗑️generated/rust/$1.log"; profile=${2:-prototype}; jobs=${3:-2}; manifest='🌎️hub/Cargo.toml'
echo "START $(date '+%H:%M:%S')" > "$log"
for attempt in 1 2 3; do
  repo cargo --store=shared --configuration="$profile" --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1
  repo cargo --store=shared --configuration="$profile" --parallelism="$jobs" --offload=never --language=en -- build --keep-going --target wasm32-wasip2 --manifest-path "$manifest" -p semio-hub-forms-component >> "$log" 2>&1
  code=$?
  tail -40 "$log" | grep -q "because --locked was passed" || break
done
echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"; exit $code
