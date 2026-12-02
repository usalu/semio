#!/bin/zsh
# Observe-only (after H441): log the fleet cache server's phys_footprint every 60 s for 6 h; never kills. The server is the `… semio/ cache` process whose parent is also a `cache` process.
for i in {1..360}; do
  for c in $(ps -axo pid=,ppid=,command= | awk '/ cache$/ {print $1" "$2}' | while read p pp; do ps -o command= -p $pp | grep -q " cache$" && echo $p; done); do
    echo "$(date +%T) child $c $(footprint -p $c 2>/dev/null | awk '/phys_footprint:/{print $2, $3; exit}')"
  done
  sleep 60
done
