#!/bin/zsh
# waits for a free slot then starts the given land: next.sh id stage
L="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403"
S="${0:h}/land1.sh"
until (( $(grep -c START $L/train.log) - $(grep -c END $L/train.log) < 2 )); do sleep 10; done
$S $L $1 $2
