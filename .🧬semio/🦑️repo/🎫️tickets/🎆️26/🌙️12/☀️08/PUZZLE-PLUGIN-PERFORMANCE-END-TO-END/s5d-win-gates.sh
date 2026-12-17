#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/s5d-win"; export LANE=s5dwin
M="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.toml"
bash "$T/native-tests.sh" "$G/unit2.log" 5000 --manifest-path "$M" -p semio-s-artifact-puzzle-5d-v1-unit-tests --lib
bash "$T/native-tests.sh" "$G/interaction.log" 4000 --manifest-path "$M" -p semio-s-artifact-puzzle-5d-interaction --lib
bash "$T/native-tests.sh" "$G/host.log" 5000 --manifest-path "$M" -p semio-s-artifact-puzzle-5d-host-admission-tests --lib
bash "$T/native-tests.sh" "$G/sharing.log" 4000 --manifest-path "$M" -p semio-s-artifact-puzzle-5d-v1 --lib apply_sharing
