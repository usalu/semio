#!/bin/bash
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
repo capacity run --memory=1024 --cpu=1 -- repo test-file "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️running-budget/🟦️.ts" > "$G/running-budget.log" 2>&1
echo "exit=$?" >> "$G/running-budget.log"
repo capacity run --memory=1024 --cpu=1 -- repo test-file "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts" > "$G/test-file-tests.log" 2>&1
echo "exit=$?" >> "$G/test-file-tests.log"
echo done > "$G/DONE"
