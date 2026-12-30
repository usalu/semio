#!/bin/sh
# 🚦️ Brings the recreated build tree up to the frozen copy and adds the crate edges the closed workspace lock needs, offline.
T=$(dirname "$0"); S=/Users/ueli/.l/raster/o/3f08/c/3b342e67ed54; W="$S/.cache/w/6fae2defda"
I=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m; B=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
python3 "$T/sync-check-into-tree.py" /Users/ueli/.l/raster/check "$S" > "$T/🗑️generated/sync-list.txt" || exit 1
cp "$W/🌎️hub/Cargo.lock" "$T/🗑️generated/closed-hub-lock.before"
RUSTC_WRAPPER="" PATH="$B:$PATH" CARGO_HOME="$I/cargo/home" RUSTC="$B/rustc" CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected "$B/cargo" metadata --offline --format-version 1 --manifest-path "$W/🌎️hub/Cargo.toml" >/dev/null || exit 1
diff "$T/🗑️generated/closed-hub-lock.before" "$W/🌎️hub/Cargo.lock"; true
