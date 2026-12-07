#!/bin/zsh
# usage: measure.sh <overlay name> before|after <log>; the gate on the 31 checked files of TC1o in that overlay, pinned bun
OVN=$1; VAR=$2; LOG=$3; OV=/Users/ueli/.l-H403/o/3f08/$OVN
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
cd $OV || exit 9
paths=("${(@f)$(cat /Users/ueli/semio-wave-sp/1206/TG5/tc1o-paths.txt)}")
$B "${0:A:h}/measure.ts" $OV $VAR $OVN $paths >> $LOG 2>&1
echo "rc=$?" >> $LOG
