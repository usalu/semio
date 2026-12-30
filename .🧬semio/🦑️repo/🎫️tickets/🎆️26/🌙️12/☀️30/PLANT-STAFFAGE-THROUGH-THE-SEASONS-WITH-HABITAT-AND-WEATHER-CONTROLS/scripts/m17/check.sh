#!/bin/bash
# 🩺️ Asks the render server for the season check of one plant: check.sh <asset> [check args…]
T="$(cd "$(dirname "$0")/../.." && pwd)"; asset="$1"; shift
cd /Users/ueli/Documents/semio && "$T/render.sh" check --asset "$asset" "$@"
