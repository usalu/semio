#!/bin/zsh
# 🏁️ The closing evidence on the catalog files as they are, inside one capacity grant (1200 MB, or MEMORY=<MB>): final.sh writes to `🗑️generated/fable-balance-b2/` whether the silhouette ops of lane REFIT-D for dancer and traveller are on disk (`refit.ts` once more: no trial copy means nothing left to change), the balance of the eight clips of lane fable-balance-b on the grids 9, fine, near and 481, the wheel and hand audits of the three walks, the largest inertia ratio and the arm range of the traveller, and the pose rows of the three people whose clip alone was edited on the copies of before that edit (`🧰️fable-balance-b/before`), to compare with the rows of the catalog files.
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; mkdir -p "$G"
cd /Users/ueli/Documents/semio && repo capacity run --memory=${MEMORY:-1200} --language=en -- zsh -c '
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
p="$S/📦️packages/🟦️typescript"; b="$U/🧰️fable-balance-b"
for a in dancer traveller-with-rolling-suitcase; do
  rm -f "$2/$a-applied.json"; zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --out "$2/$a-applied.json" > "$2/$a-applied.txt" 2>&1
  echo "$a ops: exit $?, $(grep -c REFUSED "$2/$a-applied.txt") refused, $([[ -s "$2/$a-applied.json" ]] && { cmp -s "$2/$a-applied.json" "$C/👤️humans/$a/🔣️.json" && echo "result equals the catalog file" || echo "RESULT DIFFERS"; } || echo "nothing left to change")"; rm -f "$2/$a-applied.json"
done
for q in dancer:plies-and-rises jogger:stretch leaning-person:push-off person-hanging-laundry:hang-shirt person-stretching:stretch-routine traveller-with-rolling-suitcase:pull-walk worker-with-pallet-jack:pull-walk courier-with-hand-truck:push-walk; do
  (cd "$p" && "$B" "$b/scan.ts" "$C/👤️humans/${q%%:*}/🔣️.json" "${q##*:}" 9 fine near 481)
done 2>&1 | tee "$2/scan-final.txt" | cut -c1-200
(cd "$p" && "$B" "$b/audit.ts" "$C/👤️humans/traveller-with-rolling-suitcase/🔣️.json" pull-walk --on case-wheel-patch --gap case-handle grip-l; "$B" "$b/audit.ts" "$C/👤️humans/courier-with-hand-truck/🔣️.json" push-walk --on wheel-contact-l wheel-contact-r --gap handle-grip grip-r --gap handle-grip grip-l; "$B" "$b/audit.ts" "$C/👤️humans/worker-with-pallet-jack/🔣️.json" pull-walk --on steer-contact roller-contact --gap tiller-grip grip-r; "$B" "$1/ratio.ts" "$C/👤️humans/traveller-with-rolling-suitcase/🔣️.json" pull-walk arm-l forearm-l suitcase; "$B" "$1/clearance.ts" "$C/👤️humans/traveller-with-rolling-suitcase/🔣️.json" pull-walk | grep heel) 2>&1 | tee "$2/audit-final.txt" | cut -c1-300
for a in person-hanging-laundry worker-with-pallet-jack courier-with-hand-truck; do
  (cd "$p" && "$B" "$U/🧰️fable-print-refit/measure-file.ts" "$b/before/👤️humans/$a/🔣️.json" 50,100,200,500) > "$2/$a-poses-was.txt" 2>&1
  echo "$a pose rows before the clip edit: PASS $(grep -c " PASS$" "$2/$a-poses-was.txt"), FAIL $(grep -c " FAIL$" "$2/$a-poses-was.txt")"
done' - "$K" "$G" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
