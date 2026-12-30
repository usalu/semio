#!/bin/sh
# 🔁️ Fresh copy, replay of the turns that are not live, new base, merge of the saved work: sh again.sh  (reads the live tree, writes only below the scratch folder)
set -eu
S=/private/tmp/claude-501/s/593184608116/scratchpad
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages"
free=$(df -k /System/Volumes/Data | awk 'END {print $4}'); [ "$free" -gt 15728640 ] || { echo "less than 15 GiB free"; exit 75; }
rm -rf /private/tmp/claude-501/s/593184608116/scratchpad/tree /private/tmp/claude-501/s/593184608116/scratchpad/layers /private/tmp/claude-501/s/593184608116/scratchpad/changes-slot/conflicts
mkdir "$S/layers"
python3 -I "$P/copy-tree.py" /Users/ueli/Documents/semio "$S/tree"
python3 -I "$P/fit.py" "$S/tree"
python3.12 -I "$P/replay.py" "$S/tree" "$S/layers" --live 2,5,6,7,9b,17 > "$S/replay.log" 2>&1 || :
grep -E '	(FAILED|already)' "$S/replay.log" || echo "every step applied"
[ "${1:-}" = replay ] && exit 0
tar czf "$S/base-2.tgz" -C "$S/tree" "🧰️framework/🛍️products/🦑️repo/🔨️modules" Cargo.toml Cargo.lock
python3 -I "$S/outside-2.py" "$S"
python3 -I "$P/carry.py" merge "$S/changes-slot" "$S/tree" > "$S/merge.log" || :
head -60 "$S/merge.log"
