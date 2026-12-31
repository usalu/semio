#!/bin/bash
# cmp.sh <side> <out.tsv> <specs> [batch]
SP=/private/tmp/claude-501/s/257783524748/scratchpad/speed3
rm -f $2; split=${4:-8}; all=($(cat $3)); i=0
while [ $i -lt ${#all[@]} ]; do $SP/run.sh $1 cmp.ts $2 "${all[@]:$i:$split}"; code=$?; [ $code != 0 ] && echo "batch at $i exit $code: ${all[@]:$i:$split}"; i=$((i+split)); done
