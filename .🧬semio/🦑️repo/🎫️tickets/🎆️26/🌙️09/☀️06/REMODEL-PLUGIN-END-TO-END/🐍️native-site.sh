#!/bin/sh
# 🌐️ Turns a plain-Cargo Remodel component into an audited static site candidate. Usage (repo root or anywhere): sh <this file> [component.wasm]
# Proof mode without a raw component: SEMIO_REMODEL_TRANSPILED=<transpiled dir> sh <this file>. Stages: SEMIO_REMODEL_STAGES="module site".
# https://vite.dev/guide/api-plugin.html
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
live="$(cd "$ticket/../../../../../../.." && pwd)"
source="${SEMIO_REMODEL_SOURCE_ROOT:-$HOME/.rb/rc-bdc1}"
component="${1:-$HOME/.rb/t/native/t/wasm32-wasip2/release/semio_hub_remodel_component.wasm}"
state=/Volumes/SemioBuild/state
shared="$state/b/p/m/browser/release/modules"
run="${SEMIO_REMODEL_RUN_DIR:-$ticket/🗑️generated/28/pack}"
modules="$run/modules"
transpiler="${SEMIO_NATIVE_TRANSPILE_BIN:-$state/b/p/m/browser/release/tools/native-transpile/darwin/semio-native-transpile}"
optimizer="${SEMIO_WASM_OPT_BIN:-$(ls "$state"/b/t/m/binaryen/130/darwin-arm64-*/bin/wasm-opt | head -1)}"
stages="${SEMIO_REMODEL_STAGES:-module site}"
export LC_ALL=en_US.UTF-8 SEMIO_LANGUAGE=en SEMIO_MACHINE_STATE_DIRECTORY="$state"
cd "$live"
mkdir -p "$run"

case "$stages" in *module*)
    if [ -n "${SEMIO_REMODEL_TRANSPILED:-}" ]; then
        set -- --transpiled "$SEMIO_REMODEL_TRANSPILED"
    else
        test -f "$component"
        set -- --component "$component" --transpiler "$transpiler" \
            --toolchain "$("$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc" -vV)"
    fi
    BINARYEN_CORES="${BINARYEN_CORES:-4}" /usr/bin/time -l \
        repo tools exec --light bun -- "$ticket/📜️native-module.ts" --source "$source" --out "$modules" --shared "$shared" --optimizer "$optimizer" "$@"
;; esac

case "$stages" in *site*)
    core="$(cat "$modules/core.sha256")"
    rm -rf "$run/site" "$run/candidate"
    SEMIO_REMODEL_TICKET_SOURCE_ROOT="$source" SEMIO_REMODEL_PRIVATE_MODULES="$modules" \
        SEMIO_REMODEL_OVERLAYS=off SEMIO_REMODEL_VITE_CONFIG="$ticket/📜️vite-private-modules-config.mjs" \
        SEMIO_REMODEL_SITE_OUTPUT="$run/site" SEMIO_REMODEL_CANDIDATE_DIR="$run/candidate" \
        SEMIO_REMODEL_EXPECTED_CORE_SHA256="$core" \
        SEMIO_REMODEL_OPENING_PROGRESS="${SEMIO_REMODEL_OPENING_PROGRESS:-0}" \
        SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS="${SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS:-0}" \
        sh "$ticket/🐍️release-build-1226.sh" --bundle-only
    rm -rf "$run/site"
    repo tools exec --light bun -- "$ticket/📜️audit-remodel-pages.ts" "$run/candidate" "$run/asset-audit.json"
    printf 'candidate %s\ncore %s\n' "$run/candidate" "$core"
;; esac
