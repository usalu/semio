#!/bin/sh
# usage: nest-locked.sh <cargo args>...   Runs one Cargo build for nest: queues among the nest builds first, so at most one of them waits on the lock shared with Remodel.
root="/Users/ueli/Documents/semio"
turn="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/nest-turn.lock"
shared="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock"
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never
cd "$root" || exit 1
exec /usr/bin/lockf -k "$turn" /usr/bin/lockf -k "$shared" repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- "$@"
