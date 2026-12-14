#!/bin/zsh
# 🎭️ Stages a catalog root whose entries link to the live catalog, except the asset files given as <id>=<file> pairs, and runs the check CLI on it for those assets under one capacity grant: stage.sh <stage root> <id>=<file>...
source "${0:A:h}/env.sh"
stage="$1"; shift
rm -rf "$stage"; mkdir -p "$stage/👤️humans"
for entry in "$C"/*; do [[ "${entry:t}" == "👤️humans" ]] || ln -s "$entry" "$stage/${entry:t}"; done
for entry in "$C/👤️humans"/*; do ln -s "$entry" "$stage/👤️humans/${entry:t}"; done
ids=()
for pair in "$@"; do
  id="${pair%%=*}"; file="${pair#*=}"; ids+=("$id")
  rm "$stage/👤️humans/$id"; mkdir "$stage/👤️humans/$id"
  for entry in "$C/👤️humans/$id"/*; do [[ "${entry:t}" == "🔣️.json" ]] || ln -s "$entry" "$stage/👤️humans/$id/${entry:t}"; done
  cp "$file" "$stage/👤️humans/$id/🔣️.json"
done
script="$stage/.check.zsh"
{ echo "cd '$S'"; for id in $ids; do echo "'$B' '🔨️modules/🗂️catalog/🩺️check/🟦️.ts' --catalog '$stage' --asset $id 2>&1 | tail -${TAIL:-12}"; done } > "$script"
cd "$R" && repo capacity run --memory=1500 --cpu=1 --language=en -- zsh "$script" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^Queued'
