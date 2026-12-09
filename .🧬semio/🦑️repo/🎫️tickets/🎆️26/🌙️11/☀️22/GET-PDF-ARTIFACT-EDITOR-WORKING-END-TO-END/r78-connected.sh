#!/bin/sh
ROOT=/Users/ueli/Documents/semio
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
G="$T/🗑️generated"
cd "$ROOT" || exit 1
PDF_CONNECTED_COMPONENT_PROOF="$G/r78-proof/verified-components.json" \
PDF_CONNECTED_SOURCE_ROOT=/Users/ueli/.lv/o/3f08/c/b1e6f0ebec9a \
SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=sealed SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_CACHE_BUDGET_BYTES=40GiB \
repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run > "$G/r78-connected.log" 2>&1
echo "R78-EXIT $?" >> "$G/r78-connected.log"
