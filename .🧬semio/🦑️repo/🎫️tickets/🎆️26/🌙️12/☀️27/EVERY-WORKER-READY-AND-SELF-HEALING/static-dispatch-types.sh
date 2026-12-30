#!/bin/zsh
# Place swapped on 29 December: runs requeued-37360.sh.
echo "[swap] this log holds requeued-37360.sh"
exec sh "$(cd "$(dirname "$0")" && pwd)/requeued-37360-own.sh"
