#!/bin/zsh
# usage: TAG=before chain.sh  the second profiling grant: phases of the make side, then the sampling profile of the whole file set of one asset
D="${0:A:h}"
"$D/many.sh" profile5.ts:barista profile5.ts:apple-tree
"$D/cpuprof.sh" profile4.ts apple-tree
