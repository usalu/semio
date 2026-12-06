#!/bin/zsh
# 📋 Prints the terminal receipt of every v11 browser case, group and controller (read-only).
G=${0:A:h}/🗑️generated
setopt NULL_GLOB
P=full-d1204-wasi-viewer-v11-browser
for f in $G/$P-*.status $G/$P-group.status $G/full-d1204-*-v11s-controller.status $G/full-d1204-viewer-archives-v11r/status; do
  [[ $f == *guarded* ]] && continue
  [[ -s $f ]] && print -n -- "${${f:t}#$P-}=$(head -c 18 $f | tr -d '\n') "
done
print
