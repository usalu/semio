#!/bin/sh
# usage: CASE=<folder> react-test.sh   (run under repo capacity run)
here=$(cd "$(dirname "$0")" && pwd)
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript" && exec /Users/ueli/Documents/semio/node_modules/.bin/vitest run --config "$here/vitest.react.config.ts" 2>&1
