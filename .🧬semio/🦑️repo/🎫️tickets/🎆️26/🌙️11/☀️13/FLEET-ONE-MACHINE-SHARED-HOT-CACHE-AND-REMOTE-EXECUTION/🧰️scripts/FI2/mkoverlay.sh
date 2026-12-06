#!/bin/zsh
set -e
O=$1
case "$O" in /Users/ueli/.l/3f08/*) ;; *) echo "refuse $O"; exit 2;; esac
mkdir -p "$O"
cd /Users/ueli/Documents/semio
for e in .[!.]* *; do
  [ -e "$e" ] || continue
  case "$e" in .git|.🧬semio|.cache|.%F0*|--*) continue;; esac
  cp -cR "$e" "$O/"
done
mkdir -p "$O/.🧬semio"
echo done
