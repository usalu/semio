#!/bin/zsh
# usage: check-files.sh <overlay dir> <log> <path>...; the land type check gate on those files, pinned bun
OV=$1; LOG=$2; shift 2
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TYPECHECK_CACHE=${SEMIO_TYPECHECK_CACHE:-${LOG:h}/store}
cd $OV || exit 9
$B "${0:A:h}/check-files.ts" $OV "$@" >> $LOG 2>&1
echo "rc=$?" >> $LOG
echo ALLDONE >> $LOG
