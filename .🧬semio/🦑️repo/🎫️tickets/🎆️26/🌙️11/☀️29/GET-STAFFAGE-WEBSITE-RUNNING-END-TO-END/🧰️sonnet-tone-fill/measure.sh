#!/bin/sh
# usage: measure.sh <label> <dir> <id> <den> <viewpoint>   (run under repo capacity run)
here=$(cd "$(dirname "$0")" && pwd)
gen="$here/../🗑️generated/tone-fill"
mkdir -p "$gen"
exec repo tools exec bun -- "$here/measure.ts" "$2" "$3" "$4" "$5" "$gen/$1-$3-$4-$5"
