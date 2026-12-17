#!/bin/bash
# Repoints node_modules links from the retired state-directory mount of the dependencies image to the checkout mount. Reads link paths from stdin.
OLD="/Users/ueli/Library/Caches/semio/state/3f08bbea/b/d/m/"; NEW="/Users/ueli/Documents/semio/.cache/b/d/m/"
while IFS= read -r link; do t=$(readlink "$link"); case "$t" in "$OLD"*) ln -sfn "$NEW${t#"$OLD"}" "$link";; esac; done
