#!/bin/zsh
# 🔬️ committed-repair-both.sh: runs committed-repair.test.ts of m03-cleanup-errors-stage twice with the real leases and the real accepted clean-up of live: over live's command text (expected red) and over the stage's (expected green). Every write below live is refused; leases lie in a temporary folder.
H=${0:A:h}; R=/Users/ueli/Documents/semio; N="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command"; S=$HOME/.local/share/semio/m03-cleanup-errors-stage/tree; W=${1:?scratch folder}; NW="$H/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"
BUN=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun; mkdir -p "$W"
for k in live stage; do
  T=$S; [ $k = live ] && T=$R
  python3 -I - "$S/$N/🧪️tests/committed-repair.test.ts" "$T/$N/🟦️.ts" "$R" "$W/$k.test.ts" <<'P'
import sys
q,c,R,o=sys.argv[1:];t=open(q,encoding="utf8").read()
for a,b in(('new URL("../🟦️.ts", import.meta.url)','"'+c+'"'),('from "typescript"','from "'+R+'/node_modules/typescript/lib/typescript.js"')):assert t.count(a)==1,a;t=t.replace(a,b)
t=t.replace('"../../../../../../','"'+R+'/🧰️framework/🔨️modules/🏃️process/');open(o,"w",encoding="utf8").write(t)
P
  echo "== $k"; (cd "$W" && TMPDIR="$W" SEMIO_LANGUAGE=en BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "$NW" nice -n 10 "$BUN" test --timeout 90000 "./$k.test.ts" 2>&1); echo "$k EXIT $?"
done
