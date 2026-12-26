#!/bin/bash
# 🧩️ Fills mounted files that no journal has yet: bash fill-mounts.sh <tree> [rounds]. Finds them in <tree>, copies what has arrived in live meanwhile, asks the other machines with the read-only mesh verb `read` and places them in <tree>, never over an existing file. What stays open is in 🗑️generated/live-tree/missing-round.tsv.
cd /Users/ueli/Documents/semio || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; S="$1"; export CHECK_TREE="$S"
find_missing() { for r in 🧰️framework ✏️s 🌎️hub; do python3 "$T/missing-mounts.py" "$r" 2>/dev/null; done | grep -v '\\u\|…\|literal\|🦑️repo\|🏃️process' | awk -F'\t' '$1=="missing" && $3 ~ /\.rs$/' | grep -v '🧪️tests\|\.tsv\|string-token' > "$G/missing-round.tsv"; }
for n in $(seq "${2:-3}"); do
  find_missing; [ -s "$G/missing-round.tsv" ] || break
  arrived=$(cut -f2 "$G/missing-round.tsv" | while IFS= read -r p; do [ -e "$p" ] && [ ! -e "$S/$p" ] && mkdir -p "$S/$(dirname "$p")" && cp "$p" "$S/$p" && echo x; done | wc -l | tr -d ' '); echo "$arrived arrived in live meanwhile"
  CHECK_TREE= python3 "$T/mesh-fetch.py" --origins=g1-m17,g1-m18,g1-m20,g1-m07,g1-m10,g1-m21,g1-m22,g1-m01,g1-m02,g1-m11,g1-server > "$G/mesh-round.log" 2>&1
  placed=$(python3 - "$G" "$S" <<'P'
import json, os, sys
G, S = sys.argv[1:]; placed = 0
for p, versions in json.load(open(G + '/mesh/found.json', encoding='utf8')).items():
    if os.path.exists(f'{S}/{p}'): continue
    digest = max(versions, key=lambda s: max(m for _, m in versions[s])); os.makedirs(os.path.dirname(f'{S}/{p}'), exist_ok=True); open(f'{S}/{p}', 'wb').write(open(f'{G}/mesh/{digest}', 'rb').read()); placed += 1
print(placed)
P
); echo "$(date +%H:%M:%S) $(wc -l < "$G/missing-round.tsv" | tr -d ' ') missing, $placed placed"; [ "$placed$arrived" = 00 ] && break
done
find_missing; sed 's/^/MOUNT /' "$G/missing-round.tsv"
