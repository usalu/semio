#!/bin/zsh
# usage: land-batch.sh logdir queuefile solofile batchid id=stage:after ...   the batch land of the runner, now the crash-safe land-batch2.sh
exec ${0:h}/land-batch2.sh "$@"
