#!/bin/sh
# usage: run-numeric-rust-queue.sh ; runs the EN 1997, EN 1999 and EN 1993 numeric Rust tests one repo job at a time; each log ends with "exit <code>"
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
unset SEMIO_AGENT_SESSION
export SEMIO_AGENT=numeric
until [ $(grep -c "release-live-build exit=" "$T/release-verdicts.txt") -gt 2 ]; do sleep 30; done
for spec in "1997 extruded_slope_body_matches" "1999 fatigue_and_fire_rows_follow" "1993 welded_joint_tension_is_the_transverse"; do
  set -- $spec
  repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p "semio-s-artifact-norm-en$1-schema" -- "$2" > "$T/numeric-$1.log" 2>&1; echo "exit $?" >> "$T/numeric-$1.log"
done
