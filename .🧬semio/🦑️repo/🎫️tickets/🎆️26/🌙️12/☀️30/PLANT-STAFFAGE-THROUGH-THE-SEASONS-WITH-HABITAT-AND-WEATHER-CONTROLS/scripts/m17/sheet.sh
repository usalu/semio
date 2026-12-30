#!/bin/bash
# 🖼️ Asks the render server for season sheets of one plant (catalog season file) and stacks them into one picture: sheet.sh <asset> <name> <width> <"scale:viewpoint[:stages[:flag=value,…]] ...">
T="$(cd "$(dirname "$0")/../.." && pwd)"
asset="$1"; name="$2"; width="$3"; specs="$4"
out="$T/🗑️generated/m17/$asset/$name"; rm -rf "$out"; mkdir -p "$out"; files=(); n=0
cd /Users/ueli/Documents/semio
for spec in $specs; do
  IFS=: read -r scale vp stages flags <<< "$spec"; n=$((n+1)); extra=()
  for flag in ${flags//,/ }; do extra+=("--${flag%%=*}" "${flag#*=}"); done
  r=$("$T/render.sh" preview --asset "$asset" --scale "$scale" --viewpoint "$vp" --stages "${stages:-all}" --bare --width "$width" --out "$out/$n" "${extra[@]}" 2>&1)
  echo "$r" | grep -v -E '\.(png|svg)$' | cut -c1-400
  files+=("$(echo "$r" | grep '\.png$' | head -1)")
done
node "$T/scripts/m17/stack.mjs" "$T/🗑️generated/m17/$asset/$name.png" "${files[@]}"
