#!/bin/sh
# 🔒️ Every workspace of a source tree resolves offline from its lockfile: sh loads.sh <tree> [--check]. A source that does
# not load must never reach the build queue.
tree="$(cd "$1" && pwd)" || exit 1
N=/Users/ueli/Documents/semio/.cache/native-mcp
B="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export PATH="$B:$PATH" CARGO_HOME="$N/home" RUSTC="$B/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$B/rustc" CARGO_BUILD_RUSTC_WRAPPER=
bad=0
for manifest in Cargo.toml 🌎️hub/Cargo.toml aggregate/Cargo.toml aggregate-without-bim/Cargo.toml 🧰️framework/Cargo.toml; do
  [ -f "$tree/$manifest" ] || continue
  # the generated aggregate locks are behind their manifests already in the frozen copy and checks run them unlocked:
  # they only have to resolve offline, and their lockfile is put back as it was
  locked=--locked; lock=""
  case "$manifest" in aggregate*) locked=""; lock="$tree/${manifest%Cargo.toml}Cargo.lock"; cp "$lock" "$lock.kept" ;; esac
  if error="$(cd "$tree" && cargo metadata --offline $locked --format-version 1 --manifest-path "$manifest" 2>&1 >/dev/null)"; then
    echo "loads $manifest"
  else
    echo "DOES NOT LOAD $manifest: $(printf '%s' "$error" | grep -m4 -A3 '^error' | tr '\n' ' ' | cut -c1-600)"; bad=1
  fi
  [ -z "$lock" ] || mv "$lock.kept" "$lock"
done
exit $bad
