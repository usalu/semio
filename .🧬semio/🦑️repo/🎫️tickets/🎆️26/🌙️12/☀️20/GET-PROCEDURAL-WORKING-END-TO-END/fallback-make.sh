#!/bin/bash
# 🧰️ Rebuilds site-fallback from site-graft with the worker gate, plus its traced copy: fallback-make.sh
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft
rm -rf 🗑️generated/site-fallback $g/site-trace
cp -cR 🗑️generated/site-graft 🗑️generated/site-fallback && python3 -I fallback-gate.py 🗑️generated/site-fallback && python3 -I fallback-seal.py 🗑️generated/site-fallback && node --check 🗑️generated/site-fallback/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js && python3 -I invariant-3d-prepare.py 🗑️generated/site-fallback $g/site-trace && python3 -I fallback-seal.py $g/site-trace
