#!/bin/zsh
# usage: basics-block.sh <area> <locale> — one block of the basics walk; rows already walked are skipped.
kit="${0:A:h}"
out="${OUT:-$kit/../🗑️generated/basics}"
mkdir -p "$out"
export ORIGIN="${ORIGIN:-http://localhost:6085}" WALK_SETTLE_MS=2000 WALK_RESUME=1 DEADLINE="${DEADLINE:-5400}"
exec zsh "$kit/run-direct.sh" "basics-$2" newcomer --basics "$1" --locale "$2" --out "$out/$2" --timeout 15000
