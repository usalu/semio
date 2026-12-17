#!/bin/sh
# host-side Rust edits, then the 3D release suites once, one after another in lane m5 (workspace root C:\semio for the framework crates)
H="$(cd "$(dirname "$0")" && pwd)"
T='C:\semio\.cache\t\m5\h'
cd /c/semio || exit 1
run() { out="$1"; shift; CARGO_TARGET_DIR="$T" CARGO_BUILD_BUILD_DIR="$T" CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected cargo "$@" --offline -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --message-format short > "$H/🗑️generated/$out.txt" 2>&1; echo "exit $?" >> "$H/🗑️generated/$out.txt"; }
run ws32-shard test -p semio-plugin-host-shard --lib spawned_job_event_replay
run ws32-shell test -p semio-renderer-wgpu-shell-doc-open --lib waiting
sh "$H/ws32-ct.sh" ws32-editor2 semio-s-artifact-fem-3d-editor --release
sh "$H/ws32-ct.sh" ws32-session2 semio-s-artifact-fem-3d-editor-session --release --lib
echo done > "$H/🗑️generated/ws32-final-done.txt"
