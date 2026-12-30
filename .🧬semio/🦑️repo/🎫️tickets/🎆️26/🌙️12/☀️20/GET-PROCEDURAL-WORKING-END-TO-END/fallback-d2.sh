#!/bin/bash
# ⏱️ Last D samples (one 3D drag, five rapid drags), ended at 16:29: fallback-d2.sh
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft; rm -f $g/d2-3d-one.jsonl $g/d2-2d-rapid.jsonl
(sleep $(( $(date -j -f %H:%M:%S 16:29:00 +%s) - $(date +%s) )); pkill -f fallback-d2.sh; pkill -f fallback-cases) >/dev/null 2>&1 &
killer=$!
./fallback-cases.sh 🗑️generated/site-fallback-d 2d rapid 5 $g/d2-2d-rapid.jsonl >/dev/null; python3 -I fallback-c.py $g/d2-2d-rapid.jsonl; date +%T
./fallback-cases.sh 🗑️generated/site-fallback-d 3d one 1 $g/d2-3d-one.jsonl >/dev/null; python3 -I fallback-c.py $g/d2-3d-one.jsonl; date +%T
pkill -P $killer; kill $killer
