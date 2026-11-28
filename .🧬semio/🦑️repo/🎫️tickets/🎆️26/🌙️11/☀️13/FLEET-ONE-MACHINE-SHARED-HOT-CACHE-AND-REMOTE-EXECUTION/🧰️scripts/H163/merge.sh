#!/bin/zsh
# usage: merge.sh <out-stage-dir> <stage-dir>... : union of the trees, later stages override earlier ones
out=$1; shift; rm -rf "$out"; mkdir -p "$out/tree"
for s in "$@"; do rsync -a "$s/tree/" "$out/tree/"; done
