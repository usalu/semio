#!/bin/zsh
# 🧪 Runs every xlsx test target through repo cargo without fail-fast; usage: claude-mediain-all.sh <logname>
T=${0:A:h}; R=/Users/ueli/Documents/semio
cd $R && repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml" --workspace --no-fail-fast > "$T/🗑️generated/mediain/$1.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/mediain/$1.log"
