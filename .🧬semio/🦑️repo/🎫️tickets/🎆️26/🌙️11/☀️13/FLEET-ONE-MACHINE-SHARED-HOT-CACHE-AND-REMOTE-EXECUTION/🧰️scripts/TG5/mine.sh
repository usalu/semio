#!/bin/zsh
OV=/Users/ueli/.l-H403/o/3f08/TG5m; cd $OV
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
paths=("${(@f)$(cat /Users/ueli/semio-wave-sp/1206/TG5/mine.txt)}")
BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 $B "${0:A:h}/measure.ts" $OV after mine $paths
