#!/bin/zsh
# Runs under ONE capacity grant: executes queued jobs from $G/k2-queue/TAG.job (lines: ENV=VALUE ... then "--" then cargo test args), writes $G/k2-TAG-out.txt and $G/k2-TAG.done. Stops when $G/k2-queue/STOP exists.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; Q=$G/k2-queue
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/kernel2-target CARGO_BUILD_BUILD_DIR=$G/kernel2-build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_PROFILE_DEV_OPT_LEVEL=2
cd /Users/ueli/Documents/semio/🧰️framework || exit 1
mkdir -p $Q
while [ ! -f $Q/STOP ]; do
  job=$(ls $Q/*.job 2>/dev/null | head -1)
  if [ -z "$job" ]; then sleep 3; continue; fi
  tag=$(basename $job .job); envs=$(head -1 $job); args=$(tail -n +2 $job | head -1); mv $job $job.run
  env ${=envs} $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast -p semio-framework-3d-brep-boolean --lib ${=args} > $G/k2-$tag-out.txt 2>&1
  echo "exit $?" > $G/k2-$tag.done
done
