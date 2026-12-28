#!/bin/zsh
# One bench at a time: the loan cap (N=1,000,000) on every stored drawing, unchanged host where it says base, then N.
cd "${0:A:h}"; F=🗑️generated/files; : > 🗑️generated/runs.tsv
one(){ LOAN=$1 ./sweep.sh loan$1 "" $F/$2 >> 🗑️generated/runs.tsv 2>&1; }
base(){ ./sweep.sh base "" $F/$1 >> 🗑️generated/runs.tsv 2>&1; }
for i in {1..10}; do one 1000000 rev22.bin; done
for f in rev21.bin old-0-r019.bin reload-hang-29073.bin reload-hang-108.bin store-c0af-r23.bin store-b27d-r17.bin store-gap6-d8b3-r22.bin store-gap6-7ab5-r20.bin rep-c-0.bin rep-c-12.bin; do one 1000000 $f; base $f; done
for n in 200000 500000 2000000 5000000; do one $n rev22.bin; one $n reload-hang-29073.bin; done
echo DONE >> 🗑️generated/runs.tsv
