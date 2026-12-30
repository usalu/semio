#!/bin/zsh
# Place swapped on 29 December: runs stream-decoding-typecheck.sh.
echo "[swap] this log holds stream-decoding-typecheck.sh"
exec sh "$(cd "$(dirname "$0")" && pwd)/stream-decoding-typecheck-own.sh"
