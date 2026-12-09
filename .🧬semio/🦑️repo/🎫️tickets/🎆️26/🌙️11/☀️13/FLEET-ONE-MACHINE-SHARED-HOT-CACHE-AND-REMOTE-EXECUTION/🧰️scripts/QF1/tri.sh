#!/bin/zsh
# usage: tri.sh STAGE TIPDIR RELPATH  -> shows diffs and merge-file conflict count
S=$1;G=$2;F=$3
H=$(python3 -c "import json,sys;print(json.load(open('$S/stage.json'))['bases']['$F'])")
echo "--- base->tree"; diff "$S/base/$H" "$S/tree/$F"|head -${4:-60}
echo "--- base->tip"; diff "$S/base/$H" "$G/$F"|head -${4:-60}
git merge-file -p "$S/tree/$F" "$S/base/$H" "$G/$F" | grep -c '^<<<<<<<'
