#!/bin/zsh
O=/Users/ueli/.l/3f08/boot-FI2; B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"; cd "$O/$B" || exit 9
export SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
for f in $(find 🏛️sealed/🧪️tests 🚪️door/🧪️tests 📥️source/🛗️zero-touch/🧪️tests 🚉️land/🧪️tests ⌨️command/🧪️tests ⏱️profile/📊️cpu/🧪️tests 📥️source/🔏️closure/🚪️command/🧪️tests 📥️source/🔏️closure/🔁️dependencies/🧪️tests -name "🟦️.ts" | sort); do echo "=== $f"; bun test --timeout 120000 ./$f 2>&1 | /usr/bin/grep -v "^(pass)" | tail -40; done
echo "ALLDONE"
