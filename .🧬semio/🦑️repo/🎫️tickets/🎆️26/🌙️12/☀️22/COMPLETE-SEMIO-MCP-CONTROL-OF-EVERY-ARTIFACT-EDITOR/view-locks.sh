#!/bin/sh
# 🔐️ Makes the lock files of root, hub and framework in .cache/live-tree/view again from its manifests: sh view-locks.sh. Needed after every change of a manifest there.
python3 "$(cd "$(dirname "$0")" && pwd)/view-may-write.py" || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; cd /Users/ueli/Documents/semio || exit 1; V="$PWD/.cache/live-tree/view"
CHECK_TREE="$V"; export CHECK_TREE
echo "MANIFESTS"; python3 "$T/live-manifests.py" 2>&1 | grep -v 'workspaces$' | cut -c1-280 | head -40
echo "LOCKS"; for w in . 🌎️hub 🧰️framework; do rm -f "$G/v.lock"; python3 "$T/live-lock.py" "$w" --fix "$G/v.lock" 2>&1 | grep -v manifests | cut -c1-200 | head -14; [ -s "$G/v.lock" ] && mv "$G/v.lock" "$V/$w/Cargo.lock"; done
unset CHECK_TREE; B="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
for w in 🌎️hub 🧰️framework; do cp "$V/$w/Cargo.lock" "$G/before.lock"; (cd "$V/$w" && PATH="$B:$PATH" CARGO_HOME="$PWD/../../../native-mcp/home" RUSTC="$B/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$B/rustc" cargo update --workspace --offline 2>&1 | grep -v "^ *Removing\|note:" | cut -c1-200); python3 "$T/lock-diff.py" "$G/before.lock" "$V/$w/Cargo.lock" | grep "external" | cut -c1-300; done
