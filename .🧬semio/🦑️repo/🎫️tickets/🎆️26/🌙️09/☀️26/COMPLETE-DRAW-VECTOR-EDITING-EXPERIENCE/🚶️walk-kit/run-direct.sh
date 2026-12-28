#!/bin/zsh
# usage: [ORIGIN=…] run-direct.sh <shard> <journey-ids,comma> [walk args…] — accept.sh without `repo` (fleet store down), installed Google Chrome, one state file per shard.
kit="${0:A:h}"
cd /Users/ueli/Documents/semio
export SEMIO_LANGUAGE=en WALK_CHANNEL=chrome
shard=$1 ids=$2; shift 2
exec perl -e 'alarm shift; exec @ARGV' ${DEADLINE:-3600} node "$kit/acceptance.mjs" --serve ${ORIGIN:-http://localhost:6074} --shard $shard --journey $ids "$@"
