#!/bin/sh
# H114: copies the staged files into the scratch view built by mkscratch.sh (after an edit in the stage)
S=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H114
BREL="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
(cd "$S/stage-H114/tree/$BREL" && find . -type f) | while read f; do f="${f#./}"; dest="$S/run/$BREL/$f"; [ -L "$dest" ] && continue; mkdir -p "$(dirname "$dest")"; cp -f "$S/stage-H114/tree/$BREL/$f" "$dest"; done
