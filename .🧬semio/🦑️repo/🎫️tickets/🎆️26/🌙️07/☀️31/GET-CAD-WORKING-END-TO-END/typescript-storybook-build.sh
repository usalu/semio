#!/bin/sh
# Native Storybook static build of the cad scope (one process, niced).
cd /Users/ueli/Documents/semio || exit 1
STORYBOOK_SCOPE=cad STORYBOOK_DISABLE_TELEMETRY=1 SEMIO_BUILD_MODE=prototype SEMIO_VITE_CACHE_DIRECTORY=/Users/ueli/Documents/semio/.cache/b/p/m/cad-sb-vite exec nice -n 10 "/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" node_modules/storybook/dist/bin/dispatcher.js build -c .storybook -o "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/storybook-cad-static" --test --quiet
