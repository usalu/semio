#!/bin/sh
# 🧹️ Prunes superseded units under the ticket build lock, then runs 🐍️cargo-hub-test.sh in the same turn. Usage (repo root): sh <this file> <log> check|test <cargo args>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
log="$T/🗑️generated/$1"
shift
python3 -I "$T/🐍️prune-superseded-units.py" "$T/🗑️generated/b" 20
df -h . | tail -1
sh "$T/🐍️cargo-hub-test.sh" "$@" > "$log" 2>&1
echo exit $?
grep -E "^error" "$log" | sort | uniq -c | head -40
grep -E "^test |test result|below 2.5" "$log" | tail -20
df -h . | tail -1
