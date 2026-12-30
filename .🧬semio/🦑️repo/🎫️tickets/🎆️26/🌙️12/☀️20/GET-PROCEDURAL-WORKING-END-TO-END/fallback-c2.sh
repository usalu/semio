#!/bin/bash
# 🧪️ More samples: wheel-camera runs and five more single drags of variant C and of the published folder: fallback-c2.sh
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft
./fallback-cases.sh 🗑️generated/site-fallback-c 2d wheel 4 $g/c-2d-wheel2.jsonl >/dev/null; echo "== wheel"; python3 -I fallback-c.py $g/c-2d-wheel2.jsonl
./fallback-cases.sh 🗑️generated/site-fallback-c 2d one 5 $g/c-2d-one2.jsonl >/dev/null; echo "== C one"; python3 -I fallback-c.py $g/c-2d-one2.jsonl
./fallback-cases.sh /Users/ueli/Documents/procedural.semio-tech.com 2d one 5 $g/p-2d-one2.jsonl >/dev/null; echo "== published one"; python3 -I fallback-c.py $g/p-2d-one2.jsonl
