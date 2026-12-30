#!/bin/sh
# Runs the sourcing journeys in short groups, each under its own 2048 MB capacity grant.
# Usage (from the repository root): sh <this file> <output log> <journey names...>; SOURCING_URL, SOURCING_TREE and STEPS pass through.
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION"
log="$ticket/🗑️generated/journeys/$1"
shift
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
SOURCING_TREE="${SOURCING_TREE:-/Users/ueli/t/s26}" DIRECT=1 LANGS="${LANGS:-en de}" repo --language=en capacity run --memory=2048 --jobs=1 -- "$bun" "$ticket/journeys/run.ts" "$@" > "$log" 2>&1 < /dev/null
