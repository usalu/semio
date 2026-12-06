#!/bin/zsh
# usage: mg.sh <stagedir> <relpath>  -> writes merge with markers to $OUT
S=$1;P=$2;R=/Users/ueli/Documents/semio
h=$(python3 -c "import json,sys;print(json.load(open('$S/stage.json'))['bases'][sys.argv[1]])" "$P")
cp "$S/tree/$P" $OUT.theirs; cp "$S/base/$h" $OUT.base; cp "$R/$P" $OUT.live
git merge-file -p -L stage -L base -L live $OUT.theirs $OUT.base $OUT.live > $OUT.merged
echo rc=$?
