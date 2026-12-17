#!/bin/sh
# Read-only: cargo metadata --locked per tracked Cargo.lock; prints "<status>\t<dir>" (ok, stale, other).
root=$(git rev-parse --show-toplevel); cd "$root" || exit 1
export RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= RUSTC=rustc CARGO_HOME="$root/.cache/b/r/m/cargo/home" CARGO_TARGET_DIR="${TMPDIR:-/tmp}/lock-check-target"
check() {
  d=$(dirname "$1"); [ -f "$d/Cargo.toml" ] || { printf 'nomanifest\t%s\n' "$d"; return; }
  out=$(cargo metadata --locked --offline --format-version 1 --manifest-path "$d/Cargo.toml" 2>&1 >/dev/null); rc=$?
  if [ $rc -eq 0 ]; then s=ok; elif printf '%s' "$out" | grep -q -E 'lock file .*needs to be updated|cannot update the lock file|cannot create the lock file'; then s=stale; else s=other; fi
  printf '%s\t%s\t%s\n' "$s" "$d" "$(printf '%s' "$out" | grep -m1 '^error' | cut -c1-160)"
}
export -f check 2>/dev/null
git ls-files | grep -E '(^|/)Cargo\.lock$' | grep -v tickets | while read -r l; do check "$l"; done
