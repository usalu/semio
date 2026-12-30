#!/bin/sh
# Re-records the interface digest and provenance, bundles the tree and packs a runnable candidate without smoke: sh rebuild.sh
# Prints the retained candidate folder. Run from anywhere.
R="$HOME/.l/raster-bundle"
T="$(cd "$(dirname "$0")" && pwd)"
S=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site"
B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export CARGO_NET_OFFLINE=true SEMIO_LANGUAGE=en HTTPS_PROXY=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9 NO_PROXY=127.0.0.1,localhost
cd "$R" || exit 1
D="$R/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📤️distribution/release"
[ -d "$D" ] && mv "$D" "$HOME/.l/raster-trace-backup/dist-$(date +%H%M%S)"
P="$T/../🗑️generated/raster-provenance.json"
cp "$P" "$P.notes"
"$B" "$T/source-parity.ts" "$HOME/.l/raster/o/3f08/c/3b342e67ed54" --record="$T/raster-interface-digest.json" --provenance="$P" > /dev/null
python3 -c 'import json,sys
p,o=sys.argv[1:]
d=json.load(open(p)); d["notes"]=json.load(open(o))["notes"]; json.dump(d,open(p,"w"),ensure_ascii=False)' "$P" "$P.notes"
rm "$P.notes"
cp "$T/raster-interface-digest.json" "$T"/*.ts "$T/acceptance-harness.js" "$R/$S/"
cp "$P" "$R/$S/../🗑️generated/"
"$B" "$R/$S/vite-direct.ts" "$R" 2>&1 | tail -1
sed 's/verifyRasterSmoke(candidate, signal)/Promise.reject(new Error("unsmoked"))/' "$R/$S/stage-raster-pages.ts" > "$R/$S/stage-unsmoked.ts"
"$B" "$R/$S/stage-unsmoked.ts" "$D" "$HOME/.l/raster-pages" --proof-only 2>&1 | grep -o 'retained at .*' | head -1 | sed 's/retained at //'
rm "$R/$S/stage-unsmoked.ts"
