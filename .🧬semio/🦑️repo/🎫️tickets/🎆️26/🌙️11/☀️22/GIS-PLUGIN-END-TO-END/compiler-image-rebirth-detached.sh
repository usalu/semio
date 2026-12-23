#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
SEMIO_COMPILER_CHILD_REBIRTH=waiting SEMIO_LANGUAGE=en repo ./📜️script.ts repo tools setup all worker > "$1" 2>&1
echo "exit=$?" >> "$1"
