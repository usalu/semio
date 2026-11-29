#!/bin/zsh
# usage (cwd = checkout): run-local.sh <list> <out-prefix>: runs each listed test file alone on this machine, one at a time
n=0
while read -r f; do n=$((n+1)); SEMIO_TEST_FILE_OFFLOAD=never repo test-file --lang=en "$f" > "$2.$n.txt" 2>&1; echo "$? $f" >> "$2.rc"; done < "$1"
echo done >> "$2.rc"
