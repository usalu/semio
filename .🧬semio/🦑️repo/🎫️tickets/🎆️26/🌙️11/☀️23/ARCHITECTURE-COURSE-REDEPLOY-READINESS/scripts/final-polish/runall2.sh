#!/bin/bash
cd "$(dirname "$0")"
for q in heating; do for v in 390x844 768x1024 1440x900 2560x1440; do for s in light dark; do
  echo "== $q $v $s"; NOSELECT=1 timeout 200 node runshots.mjs $v $s $q run 2>&1 | cut -c1-600
done; done; done
