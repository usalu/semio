#!/bin/zsh
# 🧊️ Runs under ONE capacity grant: executes queued jobs $G/kf-queue/TAG.job (line 1: ENV=VALUE ... ; line 2: cargo test args) with the shared kernel2 target, writes $G/kf-TAG-out.txt and $G/kf-TAG.done; stops when $G/kf-queue/STOP exists.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; Q=$G/kf-queue
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
mkdir -p $Q
while [ ! -f $Q/STOP ]; do
  job=$(ls $Q/*.job 2>/dev/null | head -1)
  if [ -z "$job" ]; then sleep 3; continue; fi
  tag=$(basename $job .job); envs=$(head -1 $job); args=$(tail -n +2 $job | head -1); mv $job $job.run
  env ${=envs} $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast ${=args} > $G/kf-$tag-out.txt 2>&1
  echo "exit $?" > $G/kf-$tag.done
done
