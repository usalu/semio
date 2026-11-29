#!/bin/zsh
T=${0:A:h}; BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun; U=${1:-http://127.0.0.1:6072/}; cd $T
for l in en de; do $BUN e2e-features.ts $l $U > 🗑️generated/e2e/d1-features-$l.log 2>&1; echo "features $l exit $?" >> 🗑️generated/e2e/d1-all.status; done
for l in en de; do $BUN e2e-journey.ts $l $U > 🗑️generated/e2e/d1-journey-$l.log 2>&1; echo "journey $l exit $?" >> 🗑️generated/e2e/d1-all.status; done
echo done >> 🗑️generated/e2e/d1-all.status
