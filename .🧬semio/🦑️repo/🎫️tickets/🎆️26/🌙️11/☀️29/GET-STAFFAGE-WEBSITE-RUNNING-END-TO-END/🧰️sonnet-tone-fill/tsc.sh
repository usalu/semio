#!/bin/sh
# usage: tsc.sh <library|react|site> (run under repo capacity run --memory=1200 --cpu=1): type-checks one package, output into the generated folder
here=$(cd "$(dirname "$0")" && pwd)
root="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
gen="$here/../🗑️generated/tsc"; mkdir -p "$gen"
case $1 in
  library) dir="$root/📦️packages/🟦️typescript"; cfg=tsconfig.json ;;
  react) dir="$root/🎯️targets/⚛️react/📦️packages/🟦️typescript"; cfg=tsconfig.json ;;
  site) dir="$root/🌐️site/📦️packages/🟦️typescript"; cfg=tsconfig.site.json ;;
esac
cd "$dir" && /Users/ueli/Documents/semio/node_modules/.bin/tsc -p "$cfg" --noEmit --pretty false > "$gen/$1.txt" 2>&1
echo "$1 exit $? errors $(grep -c 'error TS' "$gen/$1.txt")"
