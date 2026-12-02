#!/bin/sh
# 🩺️ Runs the 3D preview of one asset at the four scales, in one more pose and at one clip instant, and prints one line each: sh 🩺️all-b.sh <slug> <pose> <clip> <seconds>
HERE=$(cd "$(dirname "$0")" && pwd)
short() { grep -v "^written\|^==" | sed -e 's/(real[^)]*)//g' -e 's/3D vs 2D rendition edge deviation/2D/' -e 's/x (ahead) [-0-9.]*\.\.[-0-9.]*//' -e 's/y (up) [-0-9.]*\.\.[-0-9.]*//' -e 's/z (left) [-0-9.]*\.\.[-0-9.]*//' -e 's/volume validators/vol/' -e 's/style validators/style/' -e 's/3D envelope //' -e 's/silhouette //' -e 's/ | 3D vs realistic 2D/ real/' | tr '\n' ';'; echo; }
for s in 50 100 200 500; do sh "$HERE/🔭️look-b.sh" "$1" $s --px-per-mm $( [ $s = 500 ] && echo 60 || { [ $s = 200 ] && echo 24 || { [ $s = 100 ] && echo 14 || echo 8; }; } ) | short; done
cp "$HERE/../🗑️generated/futuristic/b/futuristic/$1-s50-contact.png" "$HERE/../🗑️generated/futuristic/b/$1-default.png"
sh "$HERE/🔭️look-b.sh" "$1" 50 --pose "$2" | grep "pose\|valid" | short
sh "$HERE/🔭️look-b.sh" "$1" 100 --clip "$3" --t "$4" | grep "pose\|valid" | short
