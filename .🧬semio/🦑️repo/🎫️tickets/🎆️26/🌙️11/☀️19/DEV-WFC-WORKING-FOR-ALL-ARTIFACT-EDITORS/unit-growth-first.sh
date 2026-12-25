#!/usr/bin/env bash
# 🥇️ Puts every waiting growth of at least 4000 MB first, once per request, so that no new booking overtakes the large unit of a running test build.
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
seen=" "; end=$(($(date +%s)+${1:-28800}))
while [ "$(date +%s)" -lt "$end" ]; do
  while read -r key megabytes; do
    [ "$megabytes" -ge 4000 ] || continue
    case "$seen" in *" $key "*) continue;; esac
    seen="$seen$key "
    echo "$(date +%H:%M) $megabytes MB"; repo scheduler prioritize "$key" 2>&1 | grep priority
  done < <(repo capacity status 2>/dev/null | sed -n 's/^\[capacity\]   waiting \([0-9a-f]*\) cargo-growth: wants [0-9]* job(s), \([0-9]*\) MB.*/\1 \2/p')
  sleep 15
done
