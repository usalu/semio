#!/bin/bash
# usage: bulk-law.sh <log> <cargo test args...>
export CARGO_TARGET_DIR='C:\t\bulk' CARGO_BUILD_BUILD_DIR='C:\t\bulk' RUST_MIN_STACK=134217728
cd "$BULK_CWD"
log="$1"; shift
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config profile.dev.debug=0 --config profile.test.debug=0 --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' "$@" > "$log" 2>&1
echo "EXIT $?" >> "$log"
