#!/bin/sh
# 🧩 Builds the named norm components with the declared component profile (the general `repo cargo` leaves them unoptimised, above the wasm limit of one million functions).
# usage: component-round.sh <prototype|release> [component …]
N="$(cd "$(dirname "$0")" && pwd)"; cd "$N/../../../../../../.." || exit 1
[ -d 🌎️hub ] || { echo "wrong root $PWD"; exit 1; }
export LC_ALL=en_US.UTF-8
mode=${1:?mode}; shift; names=
for p in ${*:-eurocode product-data energy eurocode-ground eurocode-structural eurocode-materials}; do names="$names semio-hub-norm-$p-component"; done
bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
config="$N/🗑️generated/component-profile-$mode.toml"
"$bun" "$N/component-profile.ts" "$mode" $names > "$config.raw" || exit 1
# `repo cargo` builds prototype as the dev profile
sed -e '/^profile\.prototype\.inherits=/d' -e 's/^profile\.prototype\./profile.dev./' "$config.raw" > "$config"; rm "$config.raw"
set -- --config "$config"
for p in $names; do set -- "$@" -p "$p"; done
echo "== $mode$names $(date +%T)"
repo cargo --store=shared --configuration="$mode" -- build --keep-going --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 "$@"
echo "== exit $? $(date +%T)"
