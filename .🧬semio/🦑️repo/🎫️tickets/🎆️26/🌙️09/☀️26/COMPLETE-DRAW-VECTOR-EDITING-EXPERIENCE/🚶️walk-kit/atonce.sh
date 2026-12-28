#!/bin/zsh
# 8 times by key, 8 times by click, each in a fresh browser.
kit="${0:A:h}"
export ORIGIN="${ORIGIN:-http://localhost:6085}" SEMIO_RELEASE_SOURCE WALK_SETTLE_MS=0 DEADLINE=600
for way in key click; do for i in 1 2 3 4 5 6 7 8; do
  WAY=$way zsh "$kit/run-direct.sh" atonce probe --probe "$kit/probes/atonce.mjs" --bare --locale en --out "$kit/../🗑️generated/atonce" 2>&1 | grep "^\[atonce\]\|FAIL"
done; done
