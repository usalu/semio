#!/bin/zsh
# 🧹️ Removes finished Cargo incremental sessions (idle for 3 minutes) of the current wasm build lane so a cold build fits the 40 GiB compiler image; stops when $1 (a pid) ends.
D=/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u/l
while kill -0 "$1" 2>/dev/null; do
  for d in $D/*/prototype/incremental/*(N/mm+3); do rm -rf -- "$d"; done
  sleep 60
done
