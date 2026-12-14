#!/bin/zsh
# 🪡️ Puts the silhouette ops of lane REFIT-D on top of landed clips, inside the grant of its caller: refit.sh <id>… applies `🧰️refit-D/ops/<id>.json` to the catalog file (`refit.ts` of that lane) into the generated folder and, when the result differs and the catalog file is still the one that was read, writes it over the catalog file and over the copy in landing/.
K="${0:A:h}"; G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"; L="$G/🧰️fable-balance-b/landing/👤️humans"; O="$G/🗑️generated/fable-balance-b/refit"
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
mkdir -p "$O"
for a in "$@"; do
  f="$C/👤️humans/$a/🔣️.json"; t="$O/$a.json"; rm -f "$t"; h="$(shasum -a 256 < "$f")"
  zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --out "$t" > "$O/$a.txt" 2>&1
  echo "$a: exit $?, $(grep -c REFUSED "$O/$a.txt") refused, $(tail -1 "$O/$a.txt" | cut -c1-40)"
  [[ -s "$t" ]] || continue
  [[ "$(shasum -a 256 < "$f")" == "$h" ]] || { echo "$a: the catalog file changed meanwhile, nothing written"; continue; }
  echo "$a: $(diff "$f" "$t" | grep -c '^[<>]') lines differ, clips $(python3 -c 'import json,sys; print("same" if json.load(open(sys.argv[1]))["asset"]["clips"]==json.load(open(sys.argv[2]))["asset"]["clips"] else "DIFFER")' "$f" "$t")"
  cat "$t" > "$f"; mkdir -p "$L/$a"; rm -f "$L/$a/🔣️.json"; cp "$t" "$L/$a/🔣️.json"; rm -f "$t"
done
