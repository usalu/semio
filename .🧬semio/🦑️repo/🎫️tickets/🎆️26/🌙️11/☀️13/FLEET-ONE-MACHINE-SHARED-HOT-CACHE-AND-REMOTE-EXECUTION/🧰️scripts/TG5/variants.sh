#!/bin/zsh
G="${0:A:h:h:h}/🗑️generated/TG5"; cd /Users/ueli/.l-H403/o/3f08/TG5n
run() { { /usr/bin/time -p nice -n 5 node --max-old-space-size=8000 /Users/ueli/Documents/semio/node_modules/typescript/lib/tsc.js -p $G/$1.json --extendedDiagnostics --incremental false $@[2,-1] > $G/v-$1.out 2> $G/v-$1.err; }; echo "$1 $(uptime | sed 's/.*averages://')" >> $G/variants.log; /usr/bin/grep -E "^(user|real)" $G/v-$1.err | tr '\n' ' ' >> $G/variants.log; /usr/bin/grep -E "^(Files|Check time|Total time)" $G/v-$1.out | tr '\n' ' ' >> $G/variants.log; echo "errors=$(/usr/bin/grep -c 'error TS' $G/v-$1.out)" >> $G/variants.log; }
run cfg31
run cfgshadow31
run cfg31 --isolatedDeclarations --declaration --emitDeclarationOnly --noEmit false --outDir $G/iso
echo ALLDONE >> $G/variants.log
