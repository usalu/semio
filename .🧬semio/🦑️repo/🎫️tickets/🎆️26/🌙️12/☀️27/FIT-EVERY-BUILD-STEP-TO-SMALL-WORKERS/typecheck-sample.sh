#!/bin/zsh
cd /private/tmp/claude-501/s/790779856170/scratchpad/tc; R=/Users/ueli/Documents/semio
for c in st-*.json; do l=${c%.json}
 ./run.sh $l-7 $c $R/node_modules/@typescript/typescript-darwin-arm64/lib/tsc --checkers 1 --extendedDiagnostics; grep -E '^Files:' $l-7.out
 ./run.sh $l-5 $c $(which bun) $R/node_modules/typescript/lib/tsc.js
 python3 cmp.py $l-5.out $l-7.out
done
