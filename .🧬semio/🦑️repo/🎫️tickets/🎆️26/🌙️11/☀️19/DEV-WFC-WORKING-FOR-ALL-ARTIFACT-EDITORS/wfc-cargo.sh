#!/bin/zsh
# 🧪️ Runs one cargo subcommand on a manifest; a lock file that went stale while the run waited is repaired offline and the run is repeated.
# The compiler wrapper uses the local cache only: on 24 December the shared network store stopped answering and every wrapper that touched it hung in the kernel.
# Usage: wfc-cargo.sh <log> <manifest> <subcommand> [arguments…]
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
log=$1 manifest=$2; shift 2
for attempt in 1 2 3 4 5; do
  repo ${WFC_REPO:+--repo=$WFC_REPO} cargo --store=shared --configuration=prototype -- "$1" --manifest-path "$manifest" "${@:2}" > "$log" 2>&1; code=$?
  [ $code != 0 ] && grep -qa 'cannot update the lock file' "$log" || break
  repo ${WFC_REPO:+--repo=$WFC_REPO} cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "$manifest" >/dev/null 2>&1
done
echo "exit $code after $attempt attempt(s)"
grep -aE '^error(\[E[0-9]+\])?: ' "$log" | grep -av 'could not compile' | sort | uniq -c | sort -rn | head -40 | cut -c1-240
grep -aE '^test .*FAILED$' "$log" | sort -u | head -80
grep -aE '^test result' "$log" | awk '{p+=$4;f+=$6} END{print "passed",p+0,"failed",f+0}'
exit $code
