#!/bin/sh
H="$(cd "$(dirname "$0")" && pwd)"; T='C:\semio\.cache\t\m5\h'
cd /c/semio || exit 1
CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo test -p semio-plugin-host-shard-laws spawned_job_event_replay --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$H/🗑️generated/ws32-shard2.txt" 2>&1
echo "exit $?" >> "$H/🗑️generated/ws32-shard2.txt"
