#!/bin/bash
# usage: play-independent-queue.sh <list-file>; runs lines "name<TAB>manifest<TAB>args" sequentially
H="$(cd "$(dirname "$0")" && pwd)"
while IFS=$'\t' read -r n m a; do
  [ -z "$n" ] && continue
  "$H/play-independent-pass.sh" "$n" "$m" $a
done < "$1"
