#!/bin/sh
# Promotes the sealed snapshot, retrying on promotion-lock contention.
T=$(dirname "$0")
for attempt in 1 2 3 4 5 6 7 8; do
 SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en > "$T/🗑️generated/cache-stall/promote-$attempt.log" 2>&1
 code=$?
 echo "attempt $attempt exit $code" >> "$T/🗑️generated/cache-stall/promote.log"
 [ $code -eq 0 ] && exit 0
 grep -q "no promotion lock" "$T/🗑️generated/cache-stall/promote-$attempt.log" || exit $code
 sleep 20
done
exit 1
