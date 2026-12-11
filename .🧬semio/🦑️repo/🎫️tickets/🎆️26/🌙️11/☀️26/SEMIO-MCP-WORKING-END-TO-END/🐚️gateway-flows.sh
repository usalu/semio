#!/bin/sh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"
for f in gaps surface validate validate-old artifact-id hub-folder-refusal no-artifact framework framework-capability; do
  python3 🐍️probe-flow.py "🧪️flow-$f.jsonl" 900 > "🗑️generated/gwf-$f.txt" 2>&1; echo "$f EXIT $?" >> 🗑️generated/gwf-summary.txt
done
echo ALLDONE >> 🗑️generated/gwf-summary.txt
