#!/bin/sh
# 🔒️ Runs 🐍️playground-component.sh under the ticket's shared build lock, so no other ticket build takes its memory or disk.
# Drops idle test programs first and needs 7.5 GiB of free disk (gives the lock back after 20 minutes without it). Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"
echo "lock taken $(date +%T)"
python3 -I "$ticket/🐍️drop-test-binaries.py" "$ticket/🗑️generated/b" 10
waited=0
until [ "$(df -k /System/Volumes/Data | awk 'END {print $4}')" -ge 7864320 ]; do
  [ "$waited" -lt 1200 ] || { echo "disk stayed below 7.5 GiB"; exit 5; }
  sleep 20
  waited=$((waited + 20))
done
exec sh "$ticket/🐍️playground-component.sh"
