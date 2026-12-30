#!/bin/bash
# ⏳️ wait.sh <seconds> <file…>: returns as soon as one of the files is newer than this call's start, or after the seconds; prints which.
start=$(date +%s); end=$((start + $1)); shift
while [ "$(date +%s)" -lt "$end" ]; do
  for f in "$@"; do [ -e "$f" ] && [ "$(stat -f %m "$f")" -ge "$start" ] && { echo "new: $f"; exit 0; }; done
  sleep 4
done
echo "nothing new by $(date +%H:%M:%S)"
