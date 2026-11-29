#!/bin/zsh
# 🧪 Runs one transitional xlsx lib test through repo cargo; usage: claude-mediain-test.sh <logname> <filter>
T=${0:A:h}; R=/Users/ueli/Documents/semio
cd $R && repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml" -p semio-s-artifact-stdio-xlsx-transitional --lib -- --nocapture $2 > "$T/🗑️generated/mediain/$1.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/mediain/$1.log"
