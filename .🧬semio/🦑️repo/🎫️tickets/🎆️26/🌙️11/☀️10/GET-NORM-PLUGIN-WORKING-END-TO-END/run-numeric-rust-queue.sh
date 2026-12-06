#!/bin/sh
# usage: run-numeric-rust-queue.sh ; runs the 1997 and 1999 numeric tests after the 1993 job (log numeric-1993.log) has ended, one repo job at a time
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
unset SEMIO_AGENT_SESSION
export SEMIO_AGENT=numeric
until grep -q "^exit" "$T/numeric-1993.log"; do sleep 5; done
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-en1997-schema -- extruded_slope_body_matches > "$T/numeric-1997.log" 2>&1; echo "exit $?" >> "$T/numeric-1997.log"
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-norm-en1999-schema -- fatigue_and_fire_rows_follow > "$T/numeric-1999.log" 2>&1; echo "exit $?" >> "$T/numeric-1999.log"
