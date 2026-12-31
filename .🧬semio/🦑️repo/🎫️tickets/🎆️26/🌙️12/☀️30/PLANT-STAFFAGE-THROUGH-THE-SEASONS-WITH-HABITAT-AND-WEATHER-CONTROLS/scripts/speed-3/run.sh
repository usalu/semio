#!/bin/bash
# run.sh <side> <script> args…: waits for calm memory, one bun at a time
SP=/private/tmp/claude-501/s/257783524748/scratchpad/speed3; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun|head -1)
side=$1; shift; script=$1; shift
until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" = 1 ]; do sleep 3; done
cd /Users/ueli/Documents/semio && SIDE=$side timeout_s=300 $BUN --preload $SP/pre.ts $SP/$script "$@"
