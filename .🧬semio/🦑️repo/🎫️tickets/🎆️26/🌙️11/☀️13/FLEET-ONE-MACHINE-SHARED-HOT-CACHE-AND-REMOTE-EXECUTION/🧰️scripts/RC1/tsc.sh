#!/bin/zsh
cd /Users/ueli/semio-wave-sp/1206/RC1/proof/live || exit 1
./node_modules/.bin/tsc -p tsconfig.rc1.json 2>&1 | head -60
echo "tsc exit ${pipestatus[1]}"
