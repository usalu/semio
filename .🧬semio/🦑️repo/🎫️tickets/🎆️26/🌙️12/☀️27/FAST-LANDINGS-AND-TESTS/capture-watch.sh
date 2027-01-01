#!/bin/zsh
# 🔭️ capture-watch.sh <path>...: ends as soon as every named file lies on live, and says whose text it is; or after nine hours.
cd /Users/ueli/Documents/semio || exit 9
for i in {1..1080}; do n=0; for p in "$@"; do [ -f "$p" ] || n=1; done; [ $n = 0 ] && { for p in "$@"; do echo "$(date +%T) THERE $(shasum -a 256 "$p" | cut -c1-8) ${p: -60}"; done; exit 0; }; sleep 30; done; echo "nine hours, not there"; exit 1
