#!/bin/sh
# 🎟️ Holds the shared build lock for one track, so that it can fix and rebuild several times in one turn. Usage (repo root), in the background:
#   sh <this file> <track> [minutes, default 40]
# It prints "turn starts" and creates 🗑️generated/turn-<track> when the lock is held. Then run the test scripts with SEMIO_TICKET_BUILD_LOCKED=1 (one at a time).
# End the turn with: rm 🗑️generated/turn-<track>   It also ends by itself after the given minutes, once no cargo of the ticket runs any more.
generated="$(cd "$(dirname "$0")" && pwd)/🗑️generated"
[ -n "$1" ] || { echo "usage: take-turn.sh <track> [minutes]" >&2; exit 2; }
if [ -z "$SEMIO_TURN_HELD" ]; then
  SEMIO_TURN_HELD=1 exec /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
fi
mark="$generated/turn-$1"
: > "$mark"
trap 'rm -f "$mark"' EXIT
echo "turn starts $(date +%T)"
end=$(($(date +%s) + ${2:-40} * 60))
while [ -e "$mark" ] && [ "$(date +%s)" -lt "$end" ]; do sleep 2; done
while pgrep -f "$HOME/.rb/rm/.*remodel.*Cargo.toml" > /dev/null; do sleep 2; done
echo "turn ends $(date +%T)"
