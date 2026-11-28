#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 1
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"; L="$G/ecl-build.log"; R="$G/ecl-rss.log"
: > "$R"
SEMIO_LANGUAGE=en repo cargo --configuration=release --store=shared --parallelism=1 -- build --locked --offline --target wasm32-wasip2 --manifest-path "🌎️hub/🧩️compositions/🔋️energy/🧩️component/📦️packages/🦀️rust/Cargo.toml" -p semio-hub-energy-component > "$L" 2>&1 &
pid=$!
while kill -0 "$pid" 2>/dev/null; do
  ps -axo rss=,args= | awk -v now="$(date +%H:%M:%S)" '/rustc --crate-name / && !/awk/ {match($0,/crate-name [A-Za-z0-9_]+/); printf "%s %d MB %s\n", now, $1/1024, substr($0,RSTART+11,RLENGTH-11)}' >> "$R"
  sleep 5
done
wait "$pid"; echo "exit=$?" >> "$L"
