#!/bin/sh
# 🔒️ Refreshes every Cargo workspace lock below the given roots with the pinned toolchain, bypassing the repo compiler ingress.
set -u
cd "$(dirname "$0")/../../../../../../.." || exit 1
TC="$HOME/.rustup/toolchains/$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)-aarch64-apple-darwin/bin"
export CARGO_BUILD_RUSTC="$TC/rustc" CARGO_BUILD_RUSTC_WRAPPER=
for root in "$@"; do
  find "$root" -name Cargo.lock -not -path '*/node_modules/*' -not -path '*/.cache/*' -not -path '*/target/*' | while read -r lock; do
    w=$(dirname "$lock")
    [ -f "$w/Cargo.toml" ] || continue
    if ! "$TC/cargo" metadata --offline --format-version 1 --manifest-path "$w/Cargo.toml" >/dev/null 2>&1; then
      "$TC/cargo" fetch --manifest-path "$w/Cargo.toml" >/dev/null 2>&1
      "$TC/cargo" metadata --offline --format-version 1 --manifest-path "$w/Cargo.toml" >/dev/null 2>"${TMPDIR:-/tmp}/lock-refresh.err" && echo "fetched $w" || echo "FAILED $w: $(tail -1 "${TMPDIR:-/tmp}/lock-refresh.err")"
    else
      echo "ok $w"
    fi
  done
done
