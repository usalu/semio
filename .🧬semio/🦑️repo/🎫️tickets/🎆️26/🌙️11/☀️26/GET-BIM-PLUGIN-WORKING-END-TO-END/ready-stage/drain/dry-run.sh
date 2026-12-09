#!/bin/sh
# runs the sweep test against an extraction of the staged module (the module only imports inside the tree)
S="$(cd "$(dirname "$0")" && pwd)"; R="$S/dry"; BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
rm -rf "$R"; mkdir -p "$R/🏛️service/🌐️host" "$R/🧪️tests/🧹️descriptor-sweep"
{ echo 'import{readFileSync,readdirSync,rmSync}from"node:fs";import{join}from"node:path";'; echo 'const alive=()=>false;'; grep "^export const sameCheckoutV1" "$S/host.mjs"; sed -n '/^export function liveDescriptorsV1/,/^}/p' "$S/host.mjs"; sed -n '/^export function olderBusyServiceV1/,/^}/p' "$S/host.mjs"; sed -n '/^export function liveServicesV1/,/^}/p' "$S/host.mjs"; sed -n '/^export function liveGenerationsV1/,/^}/p' "$S/host.mjs"; echo 'const HOST_POLICY_V1={predecessorStaleMilliseconds:60000};'; } > "$R/🏛️service/🌐️host/🟨️.mjs"
cp "$S/test2.ts" "$R/🧪️tests/🧹️descriptor-sweep/🟦️.ts"
cd /Users/ueli/Documents/semio/🧰️framework && $BUN test "$R/🧪️tests/🧹️descriptor-sweep/🟦️.ts" 2>&1 | tail -12 | cut -c1-200; rm -rf "$R"
