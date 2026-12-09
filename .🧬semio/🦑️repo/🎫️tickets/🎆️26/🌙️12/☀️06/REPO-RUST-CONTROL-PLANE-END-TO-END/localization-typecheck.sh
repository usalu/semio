#!/bin/sh
# usage: localization-typecheck.sh <listfile> <logfile>
split -l 150 "$1" "$2.part."
for p in "$2".part.*; do tr '\n' '\0' < "$p" | xargs -0 repo typecheck --local --no-importers -- >> "$2" 2>&1 || echo "FAILED chunk $p" >> "$2"; done
echo done >> "$2"
