#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo ./📜️script.ts dev mcp build os > "$1" 2>&1
echo "exit=$?" >> "$1"
