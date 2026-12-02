#!/bin/zsh
# usage: gcoff.sh <label> <mix> [env...]   (GC disabled, 60 s): prints arrayBuffers growth per body byte
HERE=${0:A:h}; G=${HERE:h:h}/🗑️generated/H441
L=$1; MIX=$2; shift 2
rm -rf $G/$L
$HERE/run.sh $L 60 SERVE_ENV=BUN_JSC_useGC=0 H441_RATE=100 H441_MIX=$MIX H441_SAMPLE_MS=5000 H441_BURST_EVERY=0 "$@"
python3 - $G/$L <<'PY'
import json,sys
d=sys.argv[1]
m=[json.loads(l) for l in open(d+"/metrics.jsonl")]
l=[json.loads(x) for x in open(d+"/load.jsonl")][-1]
ab=m[-1]["arrayBuffers"]-m[0]["arrayBuffers"]
b=l["stats"].get("bytesIn",0)+l["stats"].get("bytesOut",0)
print(sys.argv[1].split("/")[-1],"arrayBuffers +%d MB"%(ab>>20),"body bytes %d MB"%(b>>20),"factor %.2f"%(ab/max(b,1)),"heapUsed +%d MB"%((m[-1]["heapUsed"]-m[0]["heapUsed"])>>20))
PY
