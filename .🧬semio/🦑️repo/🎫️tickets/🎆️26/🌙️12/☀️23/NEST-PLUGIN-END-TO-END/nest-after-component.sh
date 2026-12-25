#!/bin/sh
# 🚚️ Everything between a finished nest component and the assembled site: catalog, both sessions, both bundles, assembly. Stops at the first failure. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated"
step() {
  name="$1"; shift
  echo "$(date +%T) $name starts"
  "$@" > "$out/$name.log" 2>&1 || { echo "$(date +%T) $name failed ($?)"; tail -c 1500 "$out/$name.log"; exit 1; }
  echo "$(date +%T) $name done"
}
step catalog sh "$ticket/nest-serve.sh" --generate
step session-2d sh "$ticket/nest-serve.sh" --session nest2d
step session-3d sh "$ticket/nest-serve.sh" --session nest3d
step site sh "$ticket/nest-site-build.sh" "2d 3d"
tail -5 "$out/site.log"
