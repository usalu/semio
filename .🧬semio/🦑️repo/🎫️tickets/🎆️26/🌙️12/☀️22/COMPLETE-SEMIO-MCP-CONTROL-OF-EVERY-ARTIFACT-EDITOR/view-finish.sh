#!/bin/sh
# 🏁️ After landing-all.sh: puts what live-next got after the dry run on the view (view-late.py), then all checks by name: sh view-finish.sh. Writes only .cache/live-tree/view and the tables.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; cd /Users/ueli/Documents/semio || exit 1; V="$PWD/.cache/live-tree/view"; N="$PWD/.cache/native-mcp/live-next"
python3 "$T/view-late.py"; python3 "$T/view-fixes.py"; python3 "$T/wire-encoding/apply.py" --root "$V" --check; sh "$T/view-locks.sh" | grep -v "^   semio"
python3 "$T/rehearsal-hashes.py" | tail -1; echo LOADS; sh "$T/loads.sh" "$V" | cut -c1-400
echo "IMPORTS not declared, new against live-next"; CHECK_TREE="$V" python3 "$T/live-uses.py" > "$G/v-uses.tsv" 2>/dev/null; awk -F'\t' 'NR==FNR{s[$0]=1;next} !(($1"\t"$2"\t"$3) in s){print $2"\t"$3}' "$G/n.u" "$G/v-uses.tsv" | sort -u
echo NAMES; python3 "$T/landing-names-check.py" "$V" | cut -c1-200; echo COMMANDS; python3 "$T/view-commands.py" "$V" . "$N" 2>&1 | cut -c1-600
echo UNDEFINED; python3 "$T/view-undefined.py" > "$G/undefined-view.txt" 2>&1; grep '^[0-9]' "$G/undefined-view.txt"
echo "DOUBLE IMPORTS (a hint: a module and a function may share a name)"; python3 "$T/fleet-imports.py" "$V" "$N"
echo "DELETIONS (names a merge has dropped)"; python3 "$T/view-deletions.py" | cut -c1-260
