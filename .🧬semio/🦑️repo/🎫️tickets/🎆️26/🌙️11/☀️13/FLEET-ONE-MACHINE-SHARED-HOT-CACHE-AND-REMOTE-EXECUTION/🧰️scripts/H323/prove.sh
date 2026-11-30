#!/bin/zsh
# usage (cwd = checkout): prove.sh <out-name> <stage dir below SP> <file-substring>... : proof overlay of that stage only (imports point at live files otherwise), run on idle workers through the production test-file port
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION";S=$T/🧰️scripts/H323;SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
out=$T/wave-1127/🗑️generated/H323/$1.jsonl;STAGE=$SP/$2;shift;shift;mkdir -p $T/wave-1127/🗑️generated/H323
python3 $T/🧰️scripts/H300/make-proof.py $S/proof $STAGE ${=EXTRAS} || exit 1
find $S/proof -name "🟦️.ts" -path "*🧪️tests*" | while read f; do for s in "$@"; do case "$f" in *"$s"*) echo $f;; esac; done; done > $S/files.txt
$S/slot.sh take > /dev/null || exit 1
sleep 35; rm -f $out
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun $T/🧰️scripts/H300/offload-proof.ts $out 600 2 < $S/files.txt > $out.out 2>&1
$S/slot.sh drop
python3 - "$out" <<'P'
import json,sys
for l in open(sys.argv[1]):
    r=json.loads(l);print(r["file"].split("/")[-4:-1],r.get("kind"),r.get("origin"),r.get("status"),r.get("pass"),r.get("fail"),(r.get("error") or r.get("detail") or "")[:300])
P
