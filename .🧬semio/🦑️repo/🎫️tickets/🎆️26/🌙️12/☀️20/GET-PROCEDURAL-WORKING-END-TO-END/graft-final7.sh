#!/bin/bash
# 🪴️ The fallback beside site-int: the published folder (final7, read only) with every <name>-new module of a folder grafted in:
# graft-final7.sh [folder holding procedural-new, draw-new, …] → 🗑️generated/site-f7-int[-<extras>]. A new bridge is taken when it differs.
cd "$(dirname "$0")" || exit 1
keep="${1:-$HOME/.l/3f08/keep-modules-1227}" base="${PUBLISHED:-$HOME/Documents/procedural.semio-tech.com}"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
stage=🗑️generated/f7-modules; rm -rf "$stage"; mkdir -p "$stage" || exit 1
folders=() extra=""
for new in "$keep"/*-new "$keep"/*-new2; do
  [ -d "$new" ] || continue
  name=$(basename "$new"); name=${name%-new*}
  target=$(ls -d "$base"/🔌️plugin-modules/*"️$name" "$base"/🧩️extension-modules/*"️$name" "$base"/🧩️extension-modules/*"-$name" 2>/dev/null | head -1)
  [ -n "$target" ] || { echo "no component of the site is named $name"; exit 1; }
  folder=$(basename "$target") source="$new"; [ -d "$new/$folder" ] && source="$new/$folder"
  ls "$source"/*.core*.wasm >/dev/null 2>&1 || { echo "no core wasm in $source"; exit 1; }
  if [ ! -e "$stage/$folder" ]; then folders+=("$folder"); [ "$name" = procedural ] || extra="$extra-$name"; fi
  rm -f "$stage/$folder"; ln -s "$source" "$stage/$folder"
done
[ ${#folders[@]} -gt 0 ] || { echo "no *-new module in $keep"; exit 1; }
out="🗑️generated/site-f7-int$extra" copy=🗑️generated/f7-base
rm -rf "$copy"; cp -cR "$base" "$copy" && rm -rf "$copy/.git" || exit 1
"$bun" graft-module.ts "$copy" "$out" "$stage" "${folders[@]}" || exit 1
rm -rf "$copy"
for folder in "${folders[@]}"; do
  target=$(ls -d "$out"/*-modules/"$folder" | head -1)
  if [ -f "$stage/$folder/🌉️bridge.js" ] && ! cmp -s "$stage/$folder/🌉️bridge.js" "$target/🌉️bridge.js"; then echo "bridge differs, taking the new one: $folder"; cp "$stage/$folder/🌉️bridge.js" "$target/"; fi
done
python3 -I fallback-seal.py "$out" && echo "built $out with ${folders[*]}"
