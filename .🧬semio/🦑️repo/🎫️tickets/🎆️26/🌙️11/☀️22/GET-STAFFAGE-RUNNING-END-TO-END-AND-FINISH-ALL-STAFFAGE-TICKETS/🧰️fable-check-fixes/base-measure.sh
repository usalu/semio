#!/bin/sh
# Silhouette measure rows of the two assets before the fixes (the saved originals), to compare the rows after against.
cd /Users/ueli/Documents/semio
L=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-check-fixes"
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/fable-check-fixes"
sh "$L/prove.sh" base mobility-scooter-user "$G/scooter-original.json" m
sh "$L/prove.sh" base vacuum-cleaner "$G/vacuum-original.json" m
