#!/bin/zsh
# 🧪️ Process3D selected-target gate through the sanctioned `repo cargo` ingress; usage: p3d-repo-gate.sh [cargo test args]. Log: 🗑️generated/p3d-repo.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; X=$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
cd "$X" && repo cargo --store=shared --configuration=prototype --parallelism=${P3D_PARALLELISM:-1} -- test --no-fail-fast "$@" > $G/p3d-repo.txt 2>&1
echo "p3d-repo status=$? $(date +%T)" >> $G/rust-gates-status.txt
