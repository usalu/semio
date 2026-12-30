#!/bin/sh
# 🏗️ Trial production build of the PDF site into 🗑️generated/$1. Run from the workspace root: sh <this file> <site name>.
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
PDF_SITE_NAME="$1" SEMIO_LANGUAGE=en repo capacity run --memory=3328 -- repo tools exec --light bun -- "$T/build-pdf-site.ts" build prototype > "$T/🗑️generated/lazy3d/build-$1.log" 2>&1
echo "build exit $?"
grep -m1 -o "Unowned or ambiguous distribution chunk: [^,]*" "$T/🗑️generated/lazy3d/build-$1.log"
