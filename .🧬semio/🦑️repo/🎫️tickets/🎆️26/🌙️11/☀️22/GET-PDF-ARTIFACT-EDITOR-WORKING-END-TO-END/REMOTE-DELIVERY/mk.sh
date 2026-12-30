#!/bin/zsh
# usage: mk.sh <tree-with-real-files> <dest>
set -e
here=${0:a:h}; (cd $here/$1; find . -type f ! -type l | sed 's|^\./||') > $here/list.txt
rm -rf $here/$2; mkdir -p $here/$2
python3 -I $here/farm.py $here/$2 $here/list.txt
while IFS= read -r f; do mkdir -p "$here/$2/${f:h}"; cp "$here/$1/$f" "$here/$2/$f"; done < $here/list.txt
ln -sf /Users/ueli/Documents/semio/node_modules $here/$2/node_modules 2>/dev/null || true
