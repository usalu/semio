#!/bin/sh
# 🔁️ One release round: waits for the build locks, builds the component from the current nest sources and then both sites. Usage (repo root): sh <this file> [--keep|--nest-only]
ticket="$(cd "$(dirname "$0")" && pwd)"
sh "$ticket/nest-component.sh" release "${1:---take-nest}" > "$ticket/🗑️generated/component-both.log" 2>&1
code=$?
echo "component exit $code $(date +%T)"
[ $code = 0 ] || { tail -40 "$ticket/🗑️generated/component-both.log"; exit $code; }
sh "$ticket/nest-after-component.sh"
code=$?
echo "after exit $code"
exit $code
