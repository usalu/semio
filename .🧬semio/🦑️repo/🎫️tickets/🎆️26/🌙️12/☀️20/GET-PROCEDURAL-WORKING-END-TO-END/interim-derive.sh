#!/bin/bash
# 🧪️ The interim capture: a writable clone of capture 7bc6452f715a plus the scripts of one set, sealed as its own capture. Nothing is written
# into the sealed capture. Usage: interim-derive.sh check|seal a|b|c   (check applies the scripts in memory only; seal on the coordinator's word)
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; base="$HOME/.l/3f08/c/7bc6452f715a"; tree="$HOME/.l/3f08/interim27"; mode="${1:?check|seal}"; set_="${2:?a|b|c}"
a=(examples-3d-fix.py interim-flow-host-cold.py preview-run-reasons.py)
b=("${a[@]}")
c=("${b[@]}" scene-deadline-carriers.py drawing-export-unevaluated.py drawing-export-wait.py drawing-export-progress.py bilingual-strings.py one-run-request-fix.py)
case "$set_" in a) scripts=("${a[@]}") ;; b) scripts=("${b[@]}") ;; c) scripts=("${c[@]}") ;; *) echo "unknown set $set_" >&2; exit 2 ;; esac
# EXTRA="<script.py> …" appends proven fixes, e.g. refused-turn-effects-fix.py (page TypeScript only).
for extra in ${EXTRA:-}; do scripts+=("$extra"); done
[ -f "$base/.snapshot.rows" ] || { echo "base capture missing: $base" >&2; exit 2; }
mkdir -p "$ticket/🗑️generated/interim"
report="$(python3 -I "$ticket/interim-overlay.py" "$base" "$ticket/🗑️generated/interim/check-$set_.json" "${scripts[@]}")"; echo "$report"
! echo "$report" | grep -v ': ok; ' | grep -q . || { echo "a script does not apply: nothing cloned" >&2; exit 3; }
[ "$mode" = seal ] || exit 0
[ "$(df -g "$HOME" | awk 'NR>1{print $4}')" -ge 16 ] || { echo "less than 16 GiB free" >&2; exit 4; }
[ ! -e "$tree" ] || { chmod -R u+w "$tree"; rm -rf "$tree"; }
cp -c -R -p "$base" "$tree"; chmod -R u+w "$tree"; rm -f "$tree/.snapshot.rows" "$tree/.snapshot.json"
# The checked overlay result is written into the clone, so no script runs against a real tree (some ignore their tree argument).
python3 -I - "$ticket/🗑️generated/interim/check-$set_.json" "$tree" <<'PY'
import json, os, sys
files = json.load(open(sys.argv[1], encoding="utf-8"))["files"]
for name, text in files.items():
    path = os.path.join(sys.argv[2], name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
print(f"wrote {len(files)} files into the clone")
PY
KEEP=0 NEXT="$tree" FIRST="$base" LOCKS=none RECORD=interim-sealed.txt repo capacity run --memory=1024 --cpu=2 -- python3 "$ticket/second-build/base27.py"
sealed="$(cat "$ticket/second-build/interim-sealed.txt")"
nohup bash "$ticket/hold-copy.sh" "$sealed" > /dev/null 2>&1 &
chmod -R u+w "$tree"; rm -rf "$tree"
echo "SEALED ${sealed##*/} (set $set_, held). Build it with: next-capture.sh build $sealed"
