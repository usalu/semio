#!/usr/bin/env bash
# 🔎 Second serial check round: 2D unit tests, 3D editor, dev flow.
T=$(cd "$(dirname "$0")" && pwd); P=/home/deck/semio/✏️s/🔌️plugins; G=$T/🗑️generated
run(){ n=$1; shift; bash "$T/crate-split-check-ret.sh" "$G/asy14-chk-$n.log" 2400 "$@"; }
rm -f "$G/asy14-chk2-done"
run 2d-unit --manifest-path "$P/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml" -p semio-s-artifact-puzzle-2d-unit-tests --features testkit
run 3d-editor --manifest-path "$P/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml" -p semio-s-artifact-puzzle-3d-editor
run flow --manifest-path "/home/deck/semio/✏️s/🧑‍💻dev/🌊️flow/Cargo.toml" --workspace
echo done > "$G/asy14-chk2-done"
