#!/bin/sh
# 🛬️ Dry run of the landing against the live tree of this moment, writes only tables: sh landing-dry-run.sh. Journal, staging without held groups, comparison, plan; the held groups are put back at the end.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; cd /Users/ueli/Documents/semio || exit 1
cp "$T/next-held-groups.tsv" "$G/held.kept"; trap 'cp "$G/held.kept" "$T/next-held-groups.tsv"' EXIT
python3 "$T/journal-index.py" > "$G/behind.tsv" 2> "$G/index.log" && : > "$T/next-held-groups.tsv" && python3 "$T/next-stage.py" | head -1
cp "$T/live-tree/stage.tsv" "$G/stage-full.tsv"; nice -n 10 python3 "$T/live-against-next.py" > "$G/live-against-next.tsv" && python3 "$T/landing-plan.py"; date +%T
