#!/bin/sh
# 🔎️ tsc over the files listed in 🗑️generated/lazy3d/tsconfig.json (the modules the 2D/3D split touched). Run from the workspace root.
T="$(dirname "$0")"
repo capacity run --memory=2400 -- repo tools exec --light bun -- "$PWD/node_modules/typescript/bin/tsc" -p "$T/🗑️generated/lazy3d/tsconfig.json" --noEmit --pretty false > "$T/🗑️generated/lazy3d/tsc.log" 2>&1
echo "tsc exit $?"
