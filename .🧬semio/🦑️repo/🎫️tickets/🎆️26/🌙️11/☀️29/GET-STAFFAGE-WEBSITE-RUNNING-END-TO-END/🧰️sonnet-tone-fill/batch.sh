#!/bin/sh
# usage: LABEL=<before|after> [MODULES=<modules dir>] batch.sh <case>...   with case = apple | house ; one process at a time, each under its own grant
here=$(cd "$(dirname "$0")" && pwd)
for c in "$@"; do
  case $c in
    house) set -- "🏠️houses" garden-veranda-house 500 plan ;;
    apple) set -- "🌳️vegetation" apple-tree 50 elevation ;;
  esac
  repo capacity run --memory=1200 -- "$here/measure.sh" "$LABEL" "$1" "$2" "$3" "$4" 2>&1 | tee -a "$here/../🗑️generated/tone-fill/$LABEL.full" | grep "^{"
done
