#!/bin/sh
# ⏱️ One cold native seal of a real tree: peak memory and time from /usr/bin/time -l, everything written below a new scratch folder, never
# below the tree, then a comparison with a baseline graph document and its age.
# usage: sh measure-seal.sh <measure binary> <tree> <scratch folder> [threads=4] [seconds=600] [baseline graph.json]
set -eu
[ $# -ge 3 ] || { sed -n '2,4p' "$0"; exit 2; }
binary=$1; tree=$(cd "$2" && pwd -P); mkdir -p "$3"; scratch=$(cd "$3" && pwd -P); threads=${4:-4}; seconds=${5:-600}; baseline=${6:-}
case "$scratch/" in "$tree"/*) echo "refused: the scratch folder lies inside the tree"; exit 2;; esac
[ -z "$(ls -A "$scratch")" ] || { echo "refused: the scratch folder is not empty"; exit 2; }
status=0
/usr/bin/time -l perl -e 'alarm shift; exec @ARGV or die' "$seconds" "$binary" "$tree" "$scratch/seal" "$threads" "$scratch/native.json" > "$scratch/report.txt" 2> "$scratch/time.txt" || status=$?
echo "exit=$status threads=$threads limit=${seconds}s"
cut -c1-400 "$scratch/report.txt"
awk '/ real / { print "seconds real=" $1 " user=" $3 " system=" $5 } /maximum resident set size|peak memory footprint/ { bytes = $1; $1 = ""; printf "%s=%.0f MiB\n", substr($0, 2), bytes / 1048576 }' "$scratch/time.txt"
[ "$status" -eq 0 ] || { grep -v "^ " "$scratch/time.txt" | tail -5 | cut -c1-300; exit "$status"; }
[ -f "$scratch/seal/generated-dependencies.inexact.json" ] && inexact="$scratch/seal/generated-dependencies.inexact.json" || inexact=
if [ -z "$baseline" ]; then echo "comparison: none, no baseline graph document was given"; exit 0; fi
perl -e 'printf "baseline age=%.1f hours\n", (time - (stat shift)[9]) / 3600' "$baseline"
python3 -I "$(dirname "$0")/../compare-producers.py" "$baseline" "$scratch/native.json" "$scratch/compare.json" ${inexact:+"$inexact"}
