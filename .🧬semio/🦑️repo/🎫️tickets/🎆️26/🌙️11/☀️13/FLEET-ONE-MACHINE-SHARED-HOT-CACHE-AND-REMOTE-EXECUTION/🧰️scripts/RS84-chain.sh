#!/bin/zsh
cd "$(dirname "$0")"
for i in "$@"; do echo "=== $i $(date +%H:%M:%S)"; python3 RS84-auto.py $i 2>&1 | grep -v "^base from" | cut -c1-170; done
echo CHAIN-DONE
