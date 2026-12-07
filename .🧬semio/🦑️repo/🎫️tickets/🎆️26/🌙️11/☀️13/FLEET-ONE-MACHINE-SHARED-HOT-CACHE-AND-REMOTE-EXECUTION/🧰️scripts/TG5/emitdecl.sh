#!/bin/zsh
G="${0:A:h:h:h}/🗑️generated/TG5"; OV=/Users/ueli/.l-H403/o/3f08/TG5n; cd $OV
{ /usr/bin/time -p node --max-old-space-size=10000 /Users/ueli/Documents/semio/node_modules/typescript/lib/tsc.js -p $G/cfg147.json --declaration --emitDeclarationOnly --noEmit false --outDir $G/snap --skipLibCheck --extendedDiagnostics ; } > $G/emit.out 2> $G/emit.err
echo done > $G/emit.done
