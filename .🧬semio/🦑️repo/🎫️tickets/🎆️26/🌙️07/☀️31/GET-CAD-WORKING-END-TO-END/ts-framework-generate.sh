#!/bin/sh
# 🏭️ Produces the generated inputs of the cad typecheck through their owners, one target after the other: `sh admit.sh 3500 2 sh ts-framework-generate.sh <target>...`.
for target in "$@"; do
  echo "== repo run $target"
  repo run "$target" || { echo "== FAILED $target ($?)"; exit 1; }
done
