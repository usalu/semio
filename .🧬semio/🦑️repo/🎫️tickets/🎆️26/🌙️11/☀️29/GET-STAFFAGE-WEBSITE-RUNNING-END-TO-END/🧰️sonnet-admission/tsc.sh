#!/bin/sh
cd /Users/ueli/Documents/semio
TSC=/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/typescript/bin/tsc
NODE=$(command -v node || echo /Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun)
"$NODE" --max-old-space-size=2300 "$TSC" -p "$(dirname "$0")/tsconfig.lanes.json" --pretty false
echo "tsc exit $?"
