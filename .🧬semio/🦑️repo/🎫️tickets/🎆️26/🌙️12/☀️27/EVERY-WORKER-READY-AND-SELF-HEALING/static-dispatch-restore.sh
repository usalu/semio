#!/bin/sh
# Place swapped on 29 December: runs stream-decoding-rest.sh.
echo "[swap] this log holds stream-decoding-rest.sh"
exec sh "$(cd "$(dirname "$0")" && pwd)/stream-decoding-rest-own.sh"
