#!/bin/zsh
# 🧪 Runs tests-14-2 through repo cargo; usage: claude-mediain-t142.sh <logname> [filter]
T=${0:A:h}; R=/Users/ueli/Documents/semio
cd "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧵️tests-14-2/📦️packages" 2>/dev/null; cd "$(dirname "$(find "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧵️tests-14-2" -name Cargo.toml | head -1)")"
repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-14-2 -- $2 > "$T/🗑️generated/mediain/$1.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/mediain/$1.log"
