#!/bin/sh
# usage: loadcheck.sh staged.ts live-dir
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
c="$2/🟦️.stagecheck.ts"; cp "$1" "$c"; cd /Users/ueli/Documents/semio/🧰️framework
$BUN -e "const m=await import('$c');console.log('loaded',Object.keys(m).length)"; r=$?; rm -f "$c"; exit $r
