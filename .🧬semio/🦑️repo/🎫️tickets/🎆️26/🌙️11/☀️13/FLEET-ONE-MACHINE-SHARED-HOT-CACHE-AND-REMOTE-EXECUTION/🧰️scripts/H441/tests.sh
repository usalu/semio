#!/bin/zsh
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
B="/Users/ueli/semio-wave-sp/1201/H441/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
OUT=$1; : > $OUT
cd $B
FILES=(${(f)"$(find ./🌐️remote-cache ./🗄️cas/📌️pins ./🗄️cas/🧪️tests/📈️hits ./📈️counter-ledger ./🌐️remote-execution/🛰️sidecar/🪓️deadline -type f -name '*.ts' -path '*🧪️*' ! -name 'held.ts' ! -name '*.test.ts' ! -name 'entries.ts' | sort)"})
for f in $FILES; do
  r=$(nice -n 5 $BUN test --timeout 120000 $f 2>&1 | grep -E "^ *[0-9]+ (pass|fail)$|^\(fail\)|error:" | tr '\n' ' ' | cut -c1-300)
  echo "$f => $r" >> $OUT
done
echo finished >> $OUT
