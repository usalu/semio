#!/bin/zsh
# usage (cwd = checkout): chain13.sh : H212 worker proofs file by file on the real layout through the fleet gate port (one file per call, so one lost worker costs one file): every staged test file with the cumulative stage, a failing one again on live (stage none); results G/r-<n>.json (+ .exit), the index G/index.tsv
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
n=0
one(){ id=$(print -rn -- "$1$3" | shasum | cut -c1-8); print -r -- "$3" > "$G/f-$id.txt"; zsh "$T/🧰️scripts/H212/fgate.sh" "$G/r-$id.json" "$2" tests "$G/f-$id.txt"; code=$(cat "$G/r-$id.json.exit" 2>/dev/null); printf '%s\t%s\t%s\t%s\n' "$id" "$1" "$code" "$3" >> "$G/index.tsv"; echo $code; }
for set in A:"$SP/H212/cum-A":tests-A.txt 1:"$SP/H212/stage-1":tests-1.txt; do
  name=${set%%:*}; rest=${set#*:}; stage=${rest%%:*}; list=${rest#*:}
  while IFS= read -r file; do
    [ -z "$file" ] && continue
    grep -qF "$file" "$G/done.txt" 2>/dev/null && continue
    code=$(one "$name" "$stage" "$file" | tail -1)
    [ "$code" = 1 ] && [ -f "$file" ] && one "$name-live" none "$file" > /dev/null
  done < "$G/$list"
done
echo done > "$G/chain13.status"
