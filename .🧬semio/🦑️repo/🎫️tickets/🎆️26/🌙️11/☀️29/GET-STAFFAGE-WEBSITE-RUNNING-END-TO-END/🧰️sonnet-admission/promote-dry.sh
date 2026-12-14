#!/bin/sh
cd /Users/ueli/Documents/semio || exit 2
G="$(ls -d /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE*)/🗑️generated/sonnet-admission"
SEMIO_REPO_SEAL=promote repo capacity run --memory=2000 -- repo capacity status > "$G/promote10.log" 2>&1; echo "promote exit $?" >> "$G/promote10.log"
repo capacity run --memory=2100 -- repo run @teaching/staffage-site:build --configuration=release --language=en --dry-run --graph-policy=current > "$G/dry10.log" 2>&1; echo "exit $?" >> "$G/dry10.log"
