#!/bin/zsh
# 🎭️ The check CLI on a staged catalog root whose entries link to the live catalog except one asset file, under one capacity grant: stage.sh <megabytes> <id> <file> prints the tail of the report (`✓` is clean).
source "${0:A:h}/env.sh"
mb="$1"; id="$2"; file="${3:A}"; stage="$PG/stage-$id"
rm -rf "$stage"; mkdir -p "$stage/👤️humans/$id"
for entry in "$C"/*; do [[ "${entry:t}" == "👤️humans" ]] || ln -s "$entry" "$stage/${entry:t}"; done
for entry in "$C/👤️humans"/*; do [[ "${entry:t}" == "$id" ]] || ln -s "$entry" "$stage/👤️humans/${entry:t}"; done
for entry in "$C/👤️humans/$id"/*; do [[ "${entry:t}" == "🔣️.json" ]] || ln -s "$entry" "$stage/👤️humans/$id/${entry:t}"; done
cp "$file" "$stage/👤️humans/$id/🔣️.json"
cd "$R" && repo capacity run --memory="$mb" --cpu=1 --language=en -- zsh -c "cd '$S' && '$B' '🔨️modules/🗂️catalog/🩺️check/🟦️.ts' --catalog '$stage' --asset $id 2>&1 | tail -${TAIL:-14}" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^Queued'
rm -rf "$stage"
