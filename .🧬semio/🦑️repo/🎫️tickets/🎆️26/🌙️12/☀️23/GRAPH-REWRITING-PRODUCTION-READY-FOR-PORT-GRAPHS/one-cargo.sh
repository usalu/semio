#!/bin/sh
# 🔒️ Runs one heavy build at a time on this Mac, sharing the lock file the GIS ticket's builds hold.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}" CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}" RUST_MIN_STACK="${RUST_MIN_STACK:-134217728}"
exec lockf -k "$HOME/Library/Caches/semio-gis-build.lock" "$@"
