#!/bin/sh
# usage: disk-growth-sample.sh OUTFILE
cd /Users/ueli/Documents/semio || exit 1
{ date -u +%FT%TZ; df -k / | tail -1
for d in .cache/* .cache/b/* .cache/f/* ~/.cache/semio/* ~/Library/Caches/semio/* /Users/Shared/semio-store ~/.l/*/x/* ; do [ -e "$d" ] && du -skx "$d" 2>/dev/null; done
ls -ls .cache/b/r/fixed.dmg ~/.l/*/x/*/fixed.dmg 2>/dev/null
} > "$1" 2>&1
