#!/usr/bin/env bash
# 🧷 Recreate the ticket's reduced-memory wasm-bindgen workspace (driver, shared-lock CLI, fixture proof) and verify one linked browser core through it.
# Usage: claude-browser-bindgen-chain.sh <linked-core.wasm>
set -eu
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
generated=$ticket/🗑️generated
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
[ -d "$generated/bindgen-memory/src" ] || python3 "$ticket/prepare-bindgen-memory-probe.py"
python3 -c "import pathlib,sys; pathlib.Path(sys.argv[1]).write_bytes(bytes.fromhex('0061736d0100000001070160027f7f017f030201000707010361646400000a09010700200020016a0b'))" "$generated/bindgen-memory/fixture.wasm"
[ -f "$generated/bindgen-memory/Cargo.lock" ] || (cd "$generated/bindgen-memory" && CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" "$toolchain/cargo" generate-lockfile --offline)
[ -d "$generated/bindgen-shared-lock" ] || python3 "$ticket/stage-managed-bindgen.py" prepare
[ -x "$generated/bindgen-shared-lock/target/release/wasm-bindgen" ] || python3 "$ticket/stage-managed-bindgen.py" build
[ -f "$generated/bindgen-shared-lock/fixture-ok" ] || python3 "$ticket/stage-managed-bindgen.py" fixture
python3 "$ticket/verify-current-browser-core.py" --inspect-linked-core "$1"
