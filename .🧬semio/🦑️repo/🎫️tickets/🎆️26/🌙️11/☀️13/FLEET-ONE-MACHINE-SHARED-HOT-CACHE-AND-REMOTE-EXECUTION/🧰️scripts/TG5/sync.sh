#!/bin/zsh
# usage: sync.sh ; copies the TG5 stage tree over the TG5 overlay (APFS copies, no mounts)
S=/Users/ueli/semio-wave-sp/1206/TG5/tree; OV=/Users/ueli/.l-H403/o/3f08/TG5
cd $S && find . -type f | while read f; do mkdir -p "$OV/${f:h}"; cp -f "$f" "$OV/$f"; done; echo synced
