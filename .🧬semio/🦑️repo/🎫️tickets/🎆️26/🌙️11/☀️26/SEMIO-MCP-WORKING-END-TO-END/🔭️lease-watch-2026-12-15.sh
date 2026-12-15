#!/bin/sh
cd /Users/ueli/Documents/semio
while true; do
 echo "== $(date +%H:%M:%S)"
 timeout 90 repo leases status 2>&1 | grep -ai "graph-namespace\|graph-pool\|graph-inventory" | cut -c1-300
 sleep 300
done
