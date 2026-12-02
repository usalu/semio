#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
g="$here/🗑️generated"
cd "$root"
export CAD_HYDRATION_TRACE_CORE=${CAD_HYDRATION_TRACE_CORE:-"$g/hydration-all.core.wasm"}
export S_OS_PORT=6020 CAD_URL=http://127.0.0.1:6020/ CAD_ARCHIVE_DIAGNOSTICS=1 CAD_ARCHIVE_PROBE=1
export CAD_JOURNEY_OUTPUT=${CAD_JOURNEY_OUTPUT:-"$g/hydration-instrumented-browser"}
mkdir -p "$CAD_JOURNEY_OUTPUT"
bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
"$bun" "$here/serve-cad-native.ts" > "$CAD_JOURNEY_OUTPUT/serve.log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
attempt=0
until curl -fs -m 5 -o /dev/null "$CAD_URL"; do
  kill -0 "$server" && [ "$attempt" -lt 40 ] || exit 1
  sleep 2
  attempt=$((attempt + 1))
done
expected=$(shasum -a 256 "$CAD_HYDRATION_TRACE_CORE" | cut -d' ' -f1)
served=$(curl -fs -m 30 "${CAD_URL}%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%93%90%EF%B8%8Fcad/semio_hub_cad_component.core.wasm" | shasum -a 256 | cut -d' ' -f1)
if [ "$expected" != "$served" ]; then
  printf 'Requested diagnostics digest %s, received %s\n' "$expected" "$served" >&2
  exit 3
fi
printf 'Verified private diagnostics core %s\n' "$served"
if [ "${CAD_HYDRATION_PROBE_JOURNEYS:-0}" = 1 ]; then
  sh "$here/run-journeys.sh"
else
  "$bun" "$here/probe-hydration-phase.ts" en > "$CAD_JOURNEY_OUTPUT/phase.txt" 2>&1
fi
