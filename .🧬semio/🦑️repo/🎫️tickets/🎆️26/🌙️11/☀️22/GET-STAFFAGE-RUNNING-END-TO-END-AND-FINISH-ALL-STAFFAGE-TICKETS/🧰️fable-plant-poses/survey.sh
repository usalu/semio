#!/bin/sh
# 🔭 The guard measure in every pose of every vegetation asset (or the slugs given) of a catalog root, one capacity grant per asset: survey.sh <bun> <out folder> <catalog root> <MB> [slug...]
bun="$1"; out="$2"; root="$3"; mb="$4"; shift 4
D="$(cd "$(dirname "$0")" && pwd)"; mkdir -p "$out"
[ $# -eq 0 ] && set -- $(ls "$root/🌳️vegetation")
for slug in "$@"; do
  repo capacity run --memory="$mb" --language=en -- "$bun" "$D/measure.ts" --catalog "$root" --poses "$slug" > "$out/$slug.log" 2> "$out/$slug.gate"; echo "$slug exit $?"
done
