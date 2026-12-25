#!/bin/sh
# 🚀️ Everything after the component: engines, catalog, session and bundle, publish into the site checkout, browser journeys. Stops at the first failure. Usage (repo root): sh <this file> [site checkout]
ticket="$(cd "$(dirname "$0")" && pwd)"; target="${1:-$HOME/Documents/3d-to-2d.semio-tech.com}"
export SHOOTING_ENGINE_VARIANT="${SHOOTING_ENGINE_VARIANT:-note}"
sh "$ticket/site-engines.sh" release || exit 1
sh "$ticket/site-bundle.sh" release > "$ticket/🗑️generated/site-bundle.log" 2>&1 || { echo "bundle failed"; tail -20 "$ticket/🗑️generated/site-bundle.log" | cut -c1-300; exit 2; }
echo "bundled $(date +%T)"
python3 -I "$ticket/site-publish.py" "$ticket/🗑️generated/site" "$target" || exit 3
sh "$ticket/site-journey.sh" "$target"
