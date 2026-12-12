#!/bin/bash
# Native-cargo fallback for when `repo cargo` refuses (stale native launcher): runs each test target sequentially with rustup cargo, without the repo rustc wrapper, into a target dir outside the worktree; results under 🗑️generated.
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE"
D="$HOME/Library/Caches/semio-direct"
for target in "$@"; do
  name=$(echo $target | tr ' -' '__')
  nice -n 5 ~/.cargo/bin/cargo --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config "build.target-dir=\"$D/t\"" --config "build.build-dir=\"$D/b\"" test -j ${JOBS:-4} $target > "$T/🗑️generated/result-$name.log" 2>&1
  echo "$target -> $?"
done
echo DONE
