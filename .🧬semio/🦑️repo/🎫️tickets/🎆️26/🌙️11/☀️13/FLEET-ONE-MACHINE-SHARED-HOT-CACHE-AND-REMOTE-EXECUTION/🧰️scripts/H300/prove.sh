#!/bin/zsh
# usage (cwd = checkout): STAGES="G H" prove.sh <out-name> <file-substring>...  rebuilds the proof overlay of stages A,E,B,C,D,F plus the stages named in STAGES (paths below SP, e.g. H292/stage-G) and runs the test files whose path contains one of the substrings (all when none) on idle workers; slot taken and dropped
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION";S=$T/🧰️scripts/H300;SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad;G="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations"
STAGE_DIRS=""; for x in ${=STAGES}; do STAGE_DIRS="$STAGE_DIRS $SP/$x"; done
out=$T/wave-1127/🗑️generated/H300/$1.jsonl;shift;mkdir -p $T/wave-1127/🗑️generated/H300
python3 $S/make-proof.py $S/proof $SP/H271/stage-A $SP/H277/stage-E $SP/H277/stage-B $SP/H277/stage-C $SP/H283/stage-D $SP/H286/stage-F ${=STAGE_DIRS} "+$G/🧪️tests/🏃️world" "+$G/🧵️edge-reads/🧪️tests/🐍️oracle" ${=EXTRAS} || exit 1
find $S/proof -name "🟦️.ts" -path "*🧪️tests*" | sed 's#^\./##' | while read f; do if [ $# -eq 0 ]; then echo $f; else for s in "$@"; do case "$f" in *"$s"*) echo $f;; esac; done; fi; done > $S/files.txt
$S/slot.sh take > /dev/null || exit 1
sleep 35; rm -f $out
for attempt in 1 2 3 4; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun $S/offload-proof.ts $out 600 2 < $S/files.txt > $out.out 2>&1
  python3 - "$out" <<'P'
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])] if True else []
sys.exit(0 if all(r["kind"]=="ran" for r in rows) and rows else 1)
P
  [ $? -eq 0 ] && break
  python3 - "$out" <<'P'
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])];open(sys.argv[1],"w").write("".join(json.dumps(r)+"\n" for r in rows if r["kind"]=="ran"))
P
  sleep 30
done
$S/slot.sh drop
python3 - "$out" <<'P'
import json,sys
for l in open(sys.argv[1]):
    r=json.loads(l);print(r["file"].split("/")[-4:-1],r.get("kind"),r.get("origin"),r.get("status"),r.get("pass"),r.get("fail"),(r.get("error") or r.get("detail") or "")[:150])
P
