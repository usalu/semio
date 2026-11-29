#!/bin/zsh
# usage (cwd = checkout): sweep.sh <stage-name under SP/H228> <list-file> <tag> : every test file of the list on the real layout of the stage through the fleet gate port, one file per call; rows in G/sweep-<tag>.tsv (id, stage, exit code, file); a failing file is run again on live (baseline marker stage)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H228"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
stage=$1; list=$2; tag=$3
run(){ id=$(print -rn -- "$tag$1$2" | shasum | cut -c1-8); print -r -- "$2" > "$G/f-$id.txt"; zsh "$T/🧰️scripts/H228/fgate.sh" "$G/r-$id.json" "$1" tests "$G/f-$id.txt"; code=$(cat "$G/r-$id.json.exit" 2>/dev/null); printf '%s\t%s\t%s\t%s\n' "$id" "$stage" "$code" "$2" >> "$G/sweep-$tag.tsv"; echo $code; }
while IFS= read -r file; do
  [ -z "$file" ] && continue
  code=$(run "$SP/H228/$stage" "$file" | tail -1)
  [ "$code" = 1 ] && [ -f "$file" ] && run none "$file" > /dev/null
done < "$list"
echo done > "$G/sweep-$tag.status"
