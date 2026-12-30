#!/bin/sh
# Place swapped on 29 December: runs static-dispatch-types.sh.
echo "[swap] this log holds static-dispatch-types.sh"
exec zsh "$(cd "$(dirname "$0")" && pwd)/static-dispatch-types-own.sh"
