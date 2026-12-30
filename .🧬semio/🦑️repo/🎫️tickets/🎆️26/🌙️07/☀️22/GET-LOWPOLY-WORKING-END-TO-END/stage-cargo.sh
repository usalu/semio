#!/bin/zsh
# 🦀️ The one Cargo lane on a reconciled source copy (~/.lp/work for development, STAGE=~/.lp/stage for the release): waits its turn, optionally lays the newest live sources over the stage, then runs Cargo under a memory grant.
# Usage: stage-cargo.sh <name> <lowpoly|hub|mesh|repo-relative workspace folder> <cargo verb> <args...>   Development runs wait while ~/.lp/hold exists. Env: LAY=1 (bring live edits in first), JOBS and GRANT_MB (measured: test binaries 4.9 GB each, so one job; other builds 3 jobs and 2560 MB), MIN_DISK_GIB=18   Log: 🗑️generated/<name>.log, states: 🗑️generated/stage-lane.txt
set -u
here=${0:A:h}; live=${here%%/.🧬semio/*}; out="$here/🗑️generated"; stage=${STAGE:-$HOME/.lp/work}; name=$1; place=$2; verb=$3; shift 3
if [ -z "${STAGE_LANE:-}" ]; then
  while [ "${stage:t}" != stage ] && [ -e "$HOME/.lp/hold" ]; do sleep 5; done
  echo "$name QUEUED $(date +%T)" >> "$out/stage-lane.txt"
  STAGE_LANE=1 exec /usr/bin/lockf -k "$HOME/.lp/stage.lock" zsh "$here/stage-cargo.sh" "$name" "$place" "$verb" "$@"
fi
case $place in
  lowpoly) work="$stage/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly" ;;
  hub) work="$stage/🌎️hub" ;;
  mesh) work="$stage/🧰️framework" ;;
  *) work="$stage/$place" ;;
esac
case $verb in (test) JOBS=${JOBS:-1} GRANT_MB=${GRANT_MB:-4900} ;; (*) JOBS=${JOBS:-3} GRANT_MB=${GRANT_MB:-2560} ;; esac
echo "$name START $(date +%T)" >> "$out/stage-lane.txt"
free=$(df -g /System/Volumes/Data | awk 'NR==2 {print $4}')
[ "$free" -ge "${MIN_DISK_GIB:-18}" ] || { echo "$name EXIT 3 only $free GiB free" | tee -a "$out/stage-lane.txt"; exit 3; }
if [ -n "${LAY:-}" ]; then OWN_ONLY=1 CLOSURE_ROOT=$stage python3 "$here/stage-sources.py" "$out/closure-drift.json" g1-m17 g1-m21 > "$out/$name.lay.txt" 2>&1 || { echo "$name EXIT 4 laying failed" | tee -a "$out/stage-lane.txt"; tail -5 "$out/$name.lay.txt"; exit 4; }; fi
tools=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
export PATH="$tools:$PATH" CARGO_HOME=$live/.cache/b/tmp/lowpoly-cargo-home RUSTC=$tools/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$HOME/.lp/target CARGO_BUILD_BUILD_DIR=$HOME/.lp/target-build CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_STRIP=debuginfo SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=$live SEMIO_BUILD_MODE=prototype
[ -f "$work/Cargo.toml" ] || { echo "$name EXIT 2 no workspace at $place" | tee -a "$out/stage-lane.txt"; exit 2; }
cd "$live" && sh "$here/granted.sh" ${GRANT_MB:-1280} zsh -c 'export SEMIO_WORKSPACE_ROOT=$1; cd "$2" && shift 2 && exec "$@"' lane "$stage" "$work" "$tools/cargo" "$verb" -j "${JOBS:-4}" "$@" > "$out/$name.log" 2>&1
code=$?; echo "$name EXIT $code $(date +%T)" | tee -a "$out/stage-lane.txt"; grep -A14 -E '^error' "$out/$name.log" | cut -c1-260 | head -80; grep -E '^test result|FAILED|panicked' "$out/$name.log" | head -20; exit $code
