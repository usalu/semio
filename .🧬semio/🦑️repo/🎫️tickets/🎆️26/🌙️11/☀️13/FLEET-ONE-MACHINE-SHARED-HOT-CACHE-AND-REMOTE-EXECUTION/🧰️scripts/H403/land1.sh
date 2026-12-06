#!/bin/zsh
# usage: land1.sh logdir id stage   (env LAND_AFTER): the single-stage land of the runner, now the crash-safe land1b.sh
exec ${0:h}/land1b.sh $1 ${0:h}/queue.txt ${0:h}/solo.txt $2 $3 "${LAND_AFTER-}"
