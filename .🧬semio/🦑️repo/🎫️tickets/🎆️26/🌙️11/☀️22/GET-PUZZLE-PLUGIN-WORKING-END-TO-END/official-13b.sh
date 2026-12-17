#!/usr/bin/env bash
# 🏗️ Official browser build in two parts: the memory-hungry framework step alone first, then the whole package.

g=$(cd "$(dirname "$0")" && pwd)/🗑️generated
cd /home/deck/semio || exit 1
repo run @semio-tech/framework-rs:generate --parallel=1 > "$g/off13b-generate.log" 2>&1 < /dev/null; code=$?
echo "exit $code" >> "$g/off13b-generate.log"
[ $code = 0 ] || exit $code
repo run @semio-tech/puzzle-plugin:wasm --parallel=1 > "$g/off13b-build.log" 2>&1 < /dev/null; code=$?
echo "exit $code" >> "$g/off13b-build.log"; exit $code
