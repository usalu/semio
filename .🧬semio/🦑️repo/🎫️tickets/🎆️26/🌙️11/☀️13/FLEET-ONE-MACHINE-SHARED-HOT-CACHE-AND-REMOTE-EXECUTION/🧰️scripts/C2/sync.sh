#!/bin/zsh
S=/Users/ueli/semio-wave-sp/1203/C2/stage/tree
O=/Users/ueli/.l/3f08/boot-C2
cd "$S" || exit 1
find . -type f | while IFS= read -r f; do
  d="$O/$(dirname "$f")"; mkdir -p "$d"
  case "$(realpath "$d")" in /Users/ueli/.l/3f08/boot-C2/*) cp -c "$S/$f" "$O/$f";; *) echo "refused $f"; exit 1;; esac
done
