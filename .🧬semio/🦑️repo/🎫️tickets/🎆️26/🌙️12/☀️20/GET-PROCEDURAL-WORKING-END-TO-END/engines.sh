#!/bin/bash
# ⚙️ Compiles the browser engines of the site from the sealed release capture and publishes them to the products store. Usage: engines.sh [flow|surface|editor|node-graph]...
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_REPO_SELF_REINSTALL=off SEMIO_HOST_CAPACITY_PRIORITY=interactive SEMIO_OWNED_SOURCE_SNAPSHOT="$(cat "$ticket/second-build/release27-sealed.txt")"
for engine in ${@:-flow surface editor node-graph}; do
  repo ./📜️script.ts site procedural engine "$engine" > "$ticket/🗑️generated/engine-$engine.log" 2>&1; echo "ENGINE $engine exit $? $(date +%T)"
done
echo "ENGINES DONE"
