#!/bin/zsh
G="${0:A:h:h:h}/🗑️generated/TG5"; OV=/Users/ueli/.l-H403/o/3f08/TG5n; cd $OV
rm -f $G/files.done
for n in 31 147; do node --max-old-space-size=8000 /Users/ueli/Documents/semio/node_modules/typescript/lib/tsc.js -p $G/cfg$n.json --listFilesOnly > $G/files$n.txt 2> $G/files$n.err; done
echo done > $G/files.done
