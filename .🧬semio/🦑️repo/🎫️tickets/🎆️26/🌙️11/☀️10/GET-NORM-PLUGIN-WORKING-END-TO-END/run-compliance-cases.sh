#!/bin/sh
# usage: run-compliance-cases.sh <case-dir>...   runs each compliance legacy case (no facet) sequentially
cd /Users/ueli/Documents/semio
TD=$(ls -d .🧬semio/*/*/*/*/*/GET-NORM-PLUGIN-WORKING-END-TO-END)
for c in "$@"; do
  sh "$TD/run-norm-case.sh" quick run ✏️s/🔌️plugins/📕️norm/⚖️compliance "$c" "cmp-$c"
done
