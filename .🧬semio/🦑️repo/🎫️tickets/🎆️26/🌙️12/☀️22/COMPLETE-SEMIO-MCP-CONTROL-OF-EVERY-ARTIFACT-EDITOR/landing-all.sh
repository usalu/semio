#!/bin/sh
# 🎬️ The whole rehearsal: sh landing-all.sh [--keep-numbers]. Dry run (left out with --keep-numbers), names, by-hand files, copy in .cache/live-tree/view, lock files there, static checks, new gaps against live-next. Never writes live or live-next.
python3 "$(cd "$(dirname "$0")" && pwd)/view-may-write.py" || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; cd /Users/ueli/Documents/semio || exit 1; V="$PWD/.cache/live-tree/view"
[ "$1" = --keep-numbers ] || sh "$T/landing-dry-run.sh"; python3 "$T/landing-names.py" && python3 "$T/landing-resolve.py" && python3 "$T/landing-rehearse.py" || exit 1
CHECK_TREE="$V"; export CHECK_TREE
echo "MANIFESTS"; python3 "$T/live-manifests.py" 2>&1 | grep -v 'workspaces$' | cut -c1-280 | head -40
echo "LOCKS"; for w in . 🌎️hub 🧰️framework; do rm -f "$G/v.lock"; python3 "$T/live-lock.py" "$w" --fix "$G/v.lock" 2>&1 | grep -v manifests | cut -c1-200 | head -14; [ -s "$G/v.lock" ] && mv "$G/v.lock" "$V/$w/Cargo.lock"; done
unset CHECK_TREE; B="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
for w in 🌎️hub 🧰️framework; do cp "$V/$w/Cargo.lock" "$G/before.lock"; (cd "$V/$w" && PATH="$B:$PATH" CARGO_HOME="$PWD/../../../native-mcp/home" RUSTC="$B/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$B/rustc" cargo update --workspace --offline 2>&1 | grep -v "^ *Removing\|note:" | cut -c1-200); python3 "$T/lock-diff.py" "$G/before.lock" "$V/$w/Cargo.lock" | grep "external" | cut -c1-300; done
python3 "$T/rehearsal-hashes.py"; echo "LOADS"; sh "$T/loads.sh" "$V" | cut -c1-900
echo "GAPS (mounted, included or imported, neither in the rehearsal nor a gap of live-next)"; for t in view live-next; do d="$V"; [ $t = view ] || d="$PWD/.cache/native-mcp/live-next"; CHECK_TREE="$d" python3 "$T/missing-mounts.py" 2>/dev/null | grep "^missing" | cut -f2,3 | sort > "$G/gaps-$t"; done; comm -23 "$G/gaps-view" "$G/gaps-live-next" | grep -v "🦑️repo\|^\.storybook" > "$G/new-gaps.tsv"; echo "$(grep -c "\.rs$\|Cargo.toml$" "$G/new-gaps.tsv") in Rust, $(grep -c "\.tsx*$" "$G/new-gaps.tsv") in TypeScript"; grep "\.rs$\|Cargo.toml$" "$G/new-gaps.tsv" | cut -c1-500
echo "HALVES (names the rehearsal uses, only a newer publication declares them)"; python3 "$T/journal-index.py" > /dev/null 2>&1; python3 "$T/half-changes.py" | cut -c1-400
