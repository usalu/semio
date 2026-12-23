#!/bin/sh
# 🔂️ Recuts and builds the release component under the build lock, then restarts the server and runs the live journey outside it. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
sh "$ticket/🐍️recut-build.sh" || { echo "build failed with $?"; exit 1; }
sh "$ticket/🐍️after-build-journey.sh"
