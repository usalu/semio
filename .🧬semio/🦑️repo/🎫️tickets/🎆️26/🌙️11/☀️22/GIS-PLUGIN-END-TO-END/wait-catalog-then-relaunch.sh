#!/usr/bin/env bash
# ⏳️ Waits until the Hub's catalog import resolves in the live tree (a peer is moving the dev catalog), then starts the signed relaunch loop.
T="$(cd "$(dirname "$0")" && pwd)"; W="$(cd "$T/../../../../../../.." && pwd)"
B="$W/🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts"; P="$W/✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/package.json"
until { ! grep -q 's-dev-catalog-ts' "$B"; } || [ -f "$P" ]; do sleep 60; done
echo "$(date +%H:%M) catalog import resolvable; waiting 5 min for the edit to settle"; sleep 300
SIGNED_MEMORY=4096 SIGNED_JOBS=3 exec "$T/relaunch-signed-loop.sh"
