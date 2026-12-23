#!/usr/bin/env bash
# Usage: regenerate-tile-fixtures.sh
# Prints the committed pixel quintets (paint-stroke, fill-region, fill-selection, apply-filter, transform-image) from their
# leaves' own case tables; one step, after the raster tests compile. With RASTER_SOURCES=<copy> they are written into that copy.
ticket=$(cd "$(dirname "$0")" && pwd)
"$ticket/check-raster-crates.sh" test regenerate-tile-fixtures raster-mutations-pixels-tests -- emit_committed_fixtures --ignored || exit
echo "quintets written below ${RASTER_SOURCES:-the live tree}: */🧪️tests/🧫️fixtures/🧬️mutations/"
