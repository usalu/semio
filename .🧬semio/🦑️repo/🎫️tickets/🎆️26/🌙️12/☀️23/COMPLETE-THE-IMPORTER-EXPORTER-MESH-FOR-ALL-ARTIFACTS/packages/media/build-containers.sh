#!/bin/sh
# usage: build-containers.sh <crate> [<crate>...]  — one locked cargo test per crate, log in 🗑️generated
cd /Users/ueli/Documents/semio || exit 1
L=/private/tmp/claude-501/s/201725957858/scratchpad/build.lock
G='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS/packages/media/🗑️generated'
for c in "$@"; do
  until mkdir "$L" 2>/dev/null; do sleep 30; done
  repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p "$c" --lib >"$G/$c.log" 2>&1
  echo "$c exit $?"
  rmdir "$L"
done
