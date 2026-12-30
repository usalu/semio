#!/bin/sh
# 🌳️ site-tree.sh [--dry-run]: builds ~/norms-web, the one frozen state the norms site is built from (TypeScript host and component cores on the same app channel).
# 🗒️ APFS clones only (cp -c): the sources from ~/norm-frozen on its own volume, and of the installed packages just the closure the site build imports, cloned inside the store's disk image into .cache/b/d/m/norms-web. A clone across volumes is refused. ~/norm-frozen, the shared store and the live sources are only read.
# 🔒️ Stops above 1.5 GB of growth or below 18 GB free, and ends with a proof that no symlink resolves into live (outside the own package folder) or into ~/norm-frozen. Resumable. SITE_TREE, SITE_FROZEN and SITE_LIVE override the roots.
# @see ./static-site-plan-2026-12-24.md
set -eu
here=$(cd "$(dirname "$0")" && pwd)
python3 -I "$here/site-tree.py" "$here" "$@"
[ "${1:-}" != --dry-run ] || exit 0
# 🧰️ The engine builds resolve their pinned tools below the tree itself: real copies of wasm-opt and test tools; the Rust toolchain is read in place from live (site-run.ts).
live=$(cd "$here/../../../../../../.." && pwd)
tools="$live/.cache/b/t/m" copies="${SITE_TREE:-$HOME/norms-web}/.cache/b/t/m"
for part in "$tools"/binaryen/*/* "$tools/i" "$tools/b" "$tools/receipts" "$tools"/native/cargo-nextest/*/* "$tools"/native/cargo-llvm-cov/*/* "$tools"/native/ninja/*/*; do copy="$copies/${part#"$tools/"}"; [ -n "$(ls -A "$copy" 2>/dev/null)" ] || { mkdir -p "$copy" && cp -Rp "$part/." "$copy"; }; done
# 🩹️ Display faults of the shell, TypeScript only; applied after the overlay, in this order. An applied patch stays applied.
for name in frozen trees dock surface overview render navbar shell2 lost-frozen sections-frozen pick-frozen lostbody-frozen lost-trap-frozen focus-order-frozen grip-rest-frozen lost-terminal-frozen overtaken-frozen refusal-words-frozen refused-law-frozen tree-rows-frozen whole-number-frozen refused-values-frozen unconfirmed-value-frozen unanswered-send-frozen; do
  file="$here/site-display-faults-$name.patch"
  if patch -p1 -N --dry-run -d "${SITE_TREE:-$HOME/norms-web}" < "$file" >/dev/null; then patch -p1 -N --no-backup-if-mismatch -d "${SITE_TREE:-$HOME/norms-web}" < "$file"; else echo "[site-tree] $name: already applied or does not fit" >&2; fi
done
