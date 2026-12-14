#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
for c in "manga|🏠️houses|garden-veranda-house|500|plan" "manga|🌳️vegetation|apple-tree|50|elevation" "goofy|🌳️vegetation|apple-tree|50|elevation"; do
  IFS='|'; set -- $c; unset IFS
  repo tools exec bun -- "$here/compact.ts" "$1" "$2" "$3" "$4" "$5" 2>&1 | grep '^{\|DIFF\|rror'
done
