#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🎟️ The native half of the disk booking on both halves together: its Rust tests, then a check of the program that calls it.
X="$HOME/.local/share/semio/native-cargo-books-disk-CHECK-stage"
repo stage cargo "$X" --store=shared --configuration=prototype --language=en -- test --locked -p semio-framework-repo-disk-admission; echo "[check] rust tests: exit $?"
repo stage cargo "$X" --store=shared --configuration=prototype --language=en -- check --locked -p semio-framework-repo-cli; echo "[check] rust check of the program: exit $?"
