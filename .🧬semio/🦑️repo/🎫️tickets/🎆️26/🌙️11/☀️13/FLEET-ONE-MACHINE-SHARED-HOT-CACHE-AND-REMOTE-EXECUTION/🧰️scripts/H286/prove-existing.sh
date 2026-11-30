#!/bin/zsh
# usage (cwd = checkout): [NOF=<stage dir already listed, for the control run without stage F] prove-existing.sh <out-name>  proof overlay of stages A,E,B,C,D,F plus the live generations tests; runs the load test file, the main generations test file and the idle-builder test on idle workers
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION";S=$T/🧰️scripts/H286;SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad;G="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations"
out=$T/wave-1127/🗑️generated/H286/$1.jsonl;mkdir -p $T/wave-1127/🗑️generated/H286
python3 $S/make-proof.py $S/proof $SP/H271/stage-A $SP/H277/stage-E $SP/H277/stage-B $SP/H277/stage-C $SP/H283/stage-D ${NOF:-$SP/H286/stage-F} "+$G/🧪️tests" "+$G/🔌️load/🧪️tests" || exit 1
P=$S/proof/g
printf '%s\n' $P/🔌️load/🧪️tests/🟦️.ts $P/🧪️tests/🟦️.ts $P/🔌️load/🧪️tests/🪑idle-builder/🟦️.ts > $S/files.txt
$S/slot.sh take > /dev/null || exit 1
sleep 35; rm -f $out
for attempt in 1 2 3 4; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun $S/offload-proof.ts $out 900 2 < $S/files.txt > $out.out 2>&1
  python3 - "$out" <<'P'
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])]
sys.exit(0 if rows and all(r["kind"]=="ran" for r in rows) and len(rows)>=3 else 1)
P
  [ $? -eq 0 ] && break
  python3 - "$out" <<'P'
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])];open(sys.argv[1],"w").write("".join(json.dumps(r)+"\n" for r in rows if r["kind"]=="ran"))
P
  sleep 30
done
$S/slot.sh drop
