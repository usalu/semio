#!/bin/bash
# 🪢️ The fallback of site-int.sh without Vite: the published shell with zoom fix (site-fallback-c) plus every bundle edit, the interim
# module grafted in when a modules root is given, changed scripts renamed against the published folder, resealed:
# site-int-graft.sh [modules root] → 🗑️generated/site-int-graft. Not covered by the edits: patches 40-42, 45-54 except 47 and 48.
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket" || exit 1
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
published="${PUBLISHED:-$HOME/Documents/procedural.semio-tech.com}" out=🗑️generated/site-int-graft work=🗑️generated/int-graft-work
rm -rf "${out:?}" "${work:?}"; cp -cR 🗑️generated/site-fallback-c "$work" || exit 1
for edit in counters failure pump refused-turns custody port-effects halt example-notice import-kept; do python3 -I "fallback-$edit.py" "$work" >/dev/null || { echo "bundle edit $edit failed"; exit 1; }; done
if [ -n "${1:-}" ]; then
  target=$(ls -d "$work"/🔌️plugin-modules/*procedural | head -1) stage=🗑️generated/int-modules
  folder=$(basename "$target") source="$1"; [ -d "$1/$folder" ] && source="$1/$folder"
  rm -rf "${stage:?}"; mkdir -p "$stage" && ln -s "$source" "$stage/$folder" || exit 1
  "$bun" graft-module.ts "$work" "$out" "$stage" "$folder" || exit 1
else
  cp -cR "$work" "$out" || exit 1
fi
python3 -I fallback-rename.py "$published" "$out" && python3 -I fallback-seal.py "$out" || exit 1
rm -rf "${work:?}"; echo "built $out"
