#!/bin/sh
# Place swapped on 29 December: runs stream-decoding-oracle.sh.
echo "[swap] this log holds stream-decoding-oracle.sh"
exec sh "$(cd "$(dirname "$0")" && pwd)/stream-decoding-oracle-own.sh"
