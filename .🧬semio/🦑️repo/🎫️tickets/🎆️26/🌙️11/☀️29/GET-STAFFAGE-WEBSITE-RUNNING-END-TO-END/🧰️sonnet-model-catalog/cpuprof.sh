#!/bin/zsh
# usage: cpuprof.sh <tool.ts> <asset>  the tool under bun's sampling profiler (json, 10 ms interval) inside the caller's grant; the .cpuprofile and the output go to the generated folder
D="${0:A:h}"; G="${D:h}/🗑️generated/sonnet-model-catalog"
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript || exit 1
"$B" --cpu-prof --cpu-prof-interval 10000 --cpu-prof-dir "$G" --cpu-prof-name "cpu-${1:r}-$2.cpuprofile" "$D/$1" "$2" > "$G/cpu-${1:r}-$2.txt" 2>&1
echo "cpuprof $1 $2 exit $?" >> "$G/many.${TAG:-before}.index"
