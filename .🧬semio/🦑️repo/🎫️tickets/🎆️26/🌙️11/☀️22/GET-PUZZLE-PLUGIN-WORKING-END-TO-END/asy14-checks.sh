#!/usr/bin/env bash
# 🔎 Serial cargo checks after the asy14 sync.
T=$(cd "$(dirname "$0")" && pwd); P=/home/deck/semio/✏️s/🔌️plugins; G=$T/🗑️generated
run(){ n=$1; shift; bash "$T/crate-split-check-ret.sh" "$G/asy14-chk-$n.log" 2400 "$@"; }
rm -f "$G/asy14-chk-done"
run stdio-patch --manifest-path "$P/🗄️stdio/Cargo.toml" -p semio-s-artifact-stdio-contract-editing-patch
run proc3d-model --manifest-path "$P/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml" -p semio-s-artifact-procedural-3d-model
run 2d-unit --manifest-path "$P/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml" -p semio-s-artifact-puzzle-2d-unit-tests --features testkit
run 5d-editor --manifest-path "$P/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.toml" -p semio-s-artifact-puzzle-5d-puzzle5d
echo done > "$G/asy14-chk-done"
