#!/bin/sh
# 🔒️ Write protection of a source tree for the time of a model wave: sh protect-source.sh on|off <tree> <list file>
# `on` removes the write bit of everything writable in 🧰️framework, ✏️s, 🌎️hub and of the root files and remembers it in the list; `off` gives exactly that back.
mode="$1"; tree="$2"; list="$3"
case "$mode" in
  on)
    [ ! -s "$list" ] || sh "$0" off "$tree" "$list"
    ( cd "$tree" || exit 1
      find '🧰️framework' '✏️s' '🌎️hub' \( -name node_modules -o -name target \) -prune -o \( -type f -o -type d \) -perm -u+w -print0
      find . -maxdepth 1 -type f -perm -u+w -print0 ) > "$list" || exit 1
    ( cd "$tree" && xargs -0 chmod a-w < "$list" ) ;;
  off)
    [ -s "$list" ] || exit 0
    ( cd "$tree" && xargs -0 chmod u+w < "$list" ) && rm -f "$list" ;;
  *) echo "usage: sh protect-source.sh on|off <tree> <list file>" >&2; exit 64 ;;
esac
