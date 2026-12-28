#!/bin/sh
# 🔂️ Bundles under one capacity grant; GIS_CATALOG=1 first renders the catalog and the sessions, needed after a new component. Usage: all.sh [<target folder>]
here="$(cd "$(dirname "$0")" && pwd)"
if [ "$GIS_GRANTED" != 1 ]; then cd "$here/../../../../../../../.." && GIS_GRANTED=1 exec repo capacity run --memory=1000 --language=en -- sh "$here/all.sh" "$@"; fi
( . "$here/env.sh"; [ -z "$GIS_CATALOG" ] || "$bun" "$here/catalog.ts" ) > "$here/../🗑️generated/site/catalog.log" 2>&1 || { tail -20 "$here/../🗑️generated/site/catalog.log"; exit 1; }
sh "$here/bundle.sh" "$@" > "$here/../🗑️generated/site/bundle.log" 2>&1; code=$?
grep -vE "^\s*$|assets/|    at |didn't resolve|import.meta.url" "$here/../🗑️generated/site/bundle.log" | tail -4; exit $code
