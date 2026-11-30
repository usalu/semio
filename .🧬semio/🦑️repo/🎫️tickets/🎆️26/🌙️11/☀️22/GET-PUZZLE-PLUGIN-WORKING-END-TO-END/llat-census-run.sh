#!/usr/bin/env bash
T="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
cd /home/deck/semio
log="$T/🗑️generated/llat-census.log"
repo capacity run --memory=2400 -- timeout 7000 bash "$T/llat-census.sh" > "$log" 2>&1
echo "RC:$?" >> "$log"
