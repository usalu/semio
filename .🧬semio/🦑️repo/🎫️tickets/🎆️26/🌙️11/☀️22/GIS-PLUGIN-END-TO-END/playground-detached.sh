#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo ./📜️script.ts dev playground "$1" react prototype > "$2" 2>&1
echo "exit=$?" >> "$2"
