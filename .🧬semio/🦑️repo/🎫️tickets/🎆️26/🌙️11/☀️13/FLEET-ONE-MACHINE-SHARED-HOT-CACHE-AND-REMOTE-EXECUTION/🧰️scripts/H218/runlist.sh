#!/bin/zsh
# usage (cwd = checkout): runlist.sh <list> <out-prefix>   runs each listed proof test file here, one at a time, never offloaded; writes <out-prefix>.<n>.txt and a summary line each
n=0; while read -r f; do n=$((n+1)); SEMIO_LANGUAGE=en SEMIO_TEST_FILE_OFFLOAD=never nice -n 5 repo test-file "$f" > "$2.$n.txt" 2>&1; echo "$n $(grep -E '^(passed|FAILED)' "$2.$n.txt" | head -1 | sed 's/.*(plain/(plain/') ${f##*/library/}" | cut -c1-200; done < "$1"
