#!/bin/bash
# 🧾️ Static check of .cache/live-tree/view against live-next: bash view-check.sh. Prints manifests with gaps, wanted lock changes, files that are mounted and missing (only those live-next has not as well), wrong array lengths and names semio-os-mcp uses that no longer exist.
cd /Users/ueli/Documents/semio || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"
mounts() { for r in 🧰️framework ✏️s 🌎️hub; do CHECK_TREE="$PWD/$1" python3 "$T/missing-mounts.py" "$r" 2>/dev/null; done | grep -v '\\u\|…\|literal\|🏃️process' | awk -F'\t' '$1=="missing" && $3 ~ /\.rs$/' | grep -v '\.tsv\|string-token' | sort; }
mounts .cache/native-mcp/live-next > "$G/nm.txt" & mounts .cache/live-tree/view > "$G/vm.txt" & wait
export CHECK_TREE="$PWD/.cache/live-tree/view"
echo "MANIFESTS"; python3 "$T/live-manifests.py" 2>&1 | grep -v 'workspaces$' | cut -c1-300
echo "LOCKS"; for w in . 🌎️hub; do python3 "$T/live-lock.py" "$w" 2>&1 | grep -v manifests | cut -c1-260; done
echo "MOUNTS"; comm -23 "$G/vm.txt" "$G/nm.txt"
echo "ARRAYS"; python3 "$T/array-lengths.py"
echo "USES"; python3 "$T/live-uses.py" semio-os-mcp 2>/dev/null | sort -u > "$G/view-uses.tsv"; comm -23 "$G/view-uses.tsv" <(sort -u "$G/umc.tsv" "$G/next-uses.tsv" "$G/round.tsv") | cut -c1-280
