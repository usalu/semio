#!/bin/zsh
# 🧪 Reports per-test wall time of one xlsx lib crate; usage: claude-mediain-time.sh <logname> <crate>
T=${0:A:h}; R=/Users/ueli/Documents/semio
cd $R && repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml" -p $2 --lib -- -Zunstable-options --report-time --test-threads 4 > "$T/🗑️generated/mediain/$1.log" 2>&1
echo "exit $?" >> "$T/🗑️generated/mediain/$1.log"
