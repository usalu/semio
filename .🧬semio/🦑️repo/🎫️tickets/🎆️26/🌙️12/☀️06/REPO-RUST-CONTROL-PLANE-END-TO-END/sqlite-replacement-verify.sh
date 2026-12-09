#!/usr/bin/env bash
cd "$(git rev-parse --show-toplevel)"
G="$(dirname "$0")/🗑️generated"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/488466868768/scratchpad/t
c() { nice -n 10 cargo "$@"; }
c check -j2 -p semio-framework-repo-cli --target x86_64-unknown-linux-gnu > "$G/check-linux.log" 2>&1; echo linux $?
c check -j2 -p semio-framework-repo-cli --target x86_64-pc-windows-gnu > "$G/check-windows.log" 2>&1; echo windows $?
c check -j2 -p semio-framework-repo-dashboard --target x86_64-unknown-linux-gnu > "$G/check-dashboard-linux.log" 2>&1; echo dashboard-linux $?
c check -j2 -p semio-framework-repo-dashboard --target x86_64-pc-windows-gnu > "$G/check-dashboard-windows.log" 2>&1; echo dashboard-windows $?
c check -j2 -p semio-os-kernel-db -p semio-os-kernel-db-engine -p semio-os-kernel-db-cli > "$G/check-db.log" 2>&1; echo db $?
echo finished
