#!/bin/sh
# Rebuilds rows-14-after-13 and rows-27-after-others after a change in ccy-r14 or ccy-r27. usage: sh rebuild-rows-variants-1225.sh
T=$(cd "$(dirname "$0")" && pwd); PY=/Users/ueli/Documents/semio/.venv/bin/python3
R='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any'; L="$R/✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs"
cd "$HOME/.frz" || exit 1
apply() { for n in $2; do (cd "$1" && patch -p1 -f --no-backup-if-mismatch < "$T/rows-$n-ccy-1225.patch" >/dev/null) || { echo "row $n rejected in $1"; exit 1; }; done; }
for d in v0 v1 v2 v3; do rm -rf "ccy-rows-$d"; done
cp -Rc ccy ccy-rows-v0 && apply ccy-rows-v0 "12 13 13b" || exit 1
cp -Rc ccy-rows-v0 ccy-rows-v1 && apply ccy-rows-v1 14-after-13 || exit 1
cp "ccy-r14/$R/🧬️schema/💡️inferences/📚️type-loading/🦀️.rs" "ccy-rows-v1/$R/🧬️schema/💡️inferences/📚️type-loading/🦀️.rs"
"$PY" -I -c 'import sys
new, old = (open(p, encoding="utf-8", newline="").read().split("\n") for p in sys.argv[1:3])
key = lambda s: s.split(":")[0].strip()
line = [s for s in new if "records read from" in s]
assert len(line) == 1
hits = [i for i, s in enumerate(old) if key(s) == key(line[0])]
assert len(hits) == 1
old[hits[0]] = line[0]
open(sys.argv[2], "w", encoding="utf-8", newline="").write("\n".join(old))' "ccy-r14/$L" "ccy-rows-v1/$L" || exit 1
PATCH_BASE=ccy-rows-v0 "$PY" -I "$T/make-rows-patch-1225.py" ccy-rows-v1 rows-14-after-13-ccy-1225.patch
cp -Rc ccy-rows-v1 ccy-rows-v2 && apply ccy-rows-v2 15 || exit 1
cp -Rc ccy-rows-v2 ccy-rows-v3 && apply ccy-rows-v3 27-after-others || exit 1
cp "ccy-r27/$R/🚪️io/📤️export/📒️cobie/🦀️.rs" "ccy-rows-v3/$R/🚪️io/📤️export/📒️cobie/🦀️.rs"
PATCH_BASE=ccy-rows-v2 "$PY" -I "$T/make-rows-patch-1225.py" ccy-rows-v3 rows-27-after-others-ccy-1225.patch
apply ccy-rows-v3 "6 1"; echo "full sequence applied in ccy-rows-v3"
