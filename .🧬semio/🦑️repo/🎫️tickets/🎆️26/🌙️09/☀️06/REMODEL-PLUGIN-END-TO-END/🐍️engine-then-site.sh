#!/bin/sh
# 🚦️ One hold of the build lock: the engine session's second test build into its own stage (two minutes, its result does not matter here), then the complete site build without the cameras. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
generated="$ticket/🗑️generated"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/caffeinate -i /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
echo "lock $(date +%T)"
sh "$generated/engine-build.sh" "$generated/engine-round-2" > "$generated/engine-round-2.log" 2>&1
echo "engine round 2: $(head -1 "$generated/engine-round-2.log")"
sh "$ticket/🐍️full-site-build.sh"
status=$?
echo "site build exit $status $(date +%T)"
tail -3 "$generated/full-site-build.log"
exit "$status"
