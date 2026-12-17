#!/bin/sh
# usage: probe.sh <facet> <peer>...
T=$(cd "$(dirname "$0")/.." && pwd); S=/private/tmp/claude-501/s/403530467911/scratchpad; f=$1; shift
mkdir -p $S/seals; bun $T/wedge/probe-seal.mjs $f $S/seals > $S/seal-$f.json || exit 1
d=$(python3 -c "import json;print(json.load(open('$S/seal-$f.json'))['digest'])")
for p in "$@"; do printf '%s ' $p; bun $T/emergency-gate-push.mjs $p $S/seals $d 2>/dev/null | grep '^{"peer"' | python3 -c "
import json,sys
r=json.loads(sys.stdin.read());a=r.get('answer') or {}
print((a.get('result') or {}).get('install') or r.get('error') or r)"; done
