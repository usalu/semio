#!/bin/zsh
# 🧪️ Native pinned cargo in tree2 beside the core build: 2 jobs, lowest priority, stopped below 20 % free memory or once another tree2 cargo starts.
# Usage: slow-device-cargo.sh <log> <cargo arguments…>
T=${0:A:h}; log="$T/🗑️generated/slow-device/$1.log"; shift
mkdir -p ${log:h}
tree="${SLOW_TREE:-$HOME/.cache/semio-wfc/tree2}"; lane="$tree/.cache/b/r/m/u/l/${SLOW_LANE:-p5e4dc}"; toolchain="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk
export CARGO_HOME="${SLOW_CARGO_HOME:-$tree/.cache/b/r/m/cargo/home}" CARGO_BUILD_BUILD_DIR="$lane" CARGO_TARGET_DIR="$lane/t-ce555540" RUSTC="$toolchain/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0
cd "$tree"
nice -n 19 "$toolchain/cargo" "$@" --jobs 2 > "$log" 2>&1 & pid=$!
while kill -0 $pid 2>/dev/null; do
  free=$(memory_pressure | tail -1 | grep -o '[0-9]*%' | tr -d %)
  if (( free < ${SLOW_FLOOR:-20} )); then
    pkill -TERM -P $pid; kill -TERM $pid; wait $pid; echo "stopped: free=$free%" | tee -a "$log"; exit 75
  fi
  sleep 5
done
wait $pid; code=$?
echo "exit $code"
grep -aE '^(error|warning: unused)' "$log" | sort | uniq -c | sort -rn | head -20 | cut -c1-240
grep -aE '^test .*FAILED$' "$log" | sort -u | head -40
grep -aE '^test result' "$log" | awk '{p+=$4;f+=$6} END{print "passed",p+0,"failed",f+0}'
exit $code
