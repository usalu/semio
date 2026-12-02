#!/bin/zsh
# copies every file of the stage tree into the clone overlay (the overlay is a private APFS clone, never the live tree)
S=/Users/ueli/semio-wave-sp/1201/H441/stage/tree; O=/Users/ueli/semio-wave-sp/1201/H441/ov
cd $S && find . -type f | while read f; do mkdir -p "$O/$(dirname "$f")"; cp "$f" "$O/$f"; done; echo applied
