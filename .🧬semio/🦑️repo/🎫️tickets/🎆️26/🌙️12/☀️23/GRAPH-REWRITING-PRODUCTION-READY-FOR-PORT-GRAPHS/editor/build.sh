#!/bin/sh
# 🧱️ Checks the rewriting editor and, when it compiles, runs its tests and the app laws of the artifact. Run through ../one-cargo.sh.
cd "$(dirname "$0")/../../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en
workspace="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml"
logs="$(cd "$(dirname "$0")" && pwd)/../🗑️generated/editor"
mkdir -p "$logs"
cargo() { repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@"; }
cargo check -p semio-s-artifact-trinity-rewriting-editor --manifest-path "$workspace" > "$logs/check.log" 2>&1 || { echo "check failed"; exit 1; }
cargo test -p semio-s-artifact-trinity-rewriting-editor --manifest-path "$workspace" -- --test-threads=2 --nocapture > "$logs/test.log" 2>&1 || echo "editor tests failed"
cargo test -p semio-s-artifact-trinity-rewriting-inferences --manifest-path "$workspace" -- --test-threads=2 > "$logs/inferences.log" 2>&1 || echo "inferences tests failed"
cargo test -p semio-s-artifact-trinity-rewriting-v1 --manifest-path "$workspace" -- --test-threads=2 > "$logs/v1.log" 2>&1 || echo "artifact tests failed"
