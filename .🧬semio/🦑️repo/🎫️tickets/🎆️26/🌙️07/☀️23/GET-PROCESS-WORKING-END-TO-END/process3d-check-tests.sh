#!/bin/zsh
# 🔎️ Batch-compiles every Process3D test target with --keep-going on the shared store. Log: 🗑️generated/process3d-check.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; X=$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d
export SEMIO_LANGUAGE=en
cd "$X" && repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --workspace --tests --keep-going > $G/process3d-check.txt 2>&1
echo "process3d-check status=$? $(date +%T)" >> $G/rust-gates-status.txt
