#!/bin/sh
# 🧭️ Tests the CAD crates that need no UI scene, then compiles the engine libraries without their tests; for times when a shared UI file is missing.
# Usage: engine-first.sh <log prefix>
here="$(cd "$(dirname "$0")" && pwd)"; export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
CAD_CRATES="-interaction-spec -typology" sh "$here/native-cad-tests.sh" > "$1.spec.log" 2>&1; echo "spec tests exit $?"
cd "$here/../../../../../../.." || exit 2
repo cargo --offload=never --store=shared --configuration=prototype -- build --lib -p semio-s-artifact-cad-cad-interaction --locked --manifest-path '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml' > "$1.engine.log" 2>&1; echo "engine build exit $?"
