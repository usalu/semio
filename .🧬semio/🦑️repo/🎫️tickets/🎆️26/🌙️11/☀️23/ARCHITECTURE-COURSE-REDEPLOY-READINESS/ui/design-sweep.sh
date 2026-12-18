#!/bin/sh
# Runs the design sweep one (viewport, scheme, part) at a time, retrying a crashed browser (the machine is shared and loaded).
cd "$(dirname "$0")"
run() { for try in 1 2; do node design-shots.mjs "$@" && return; sleep 5; done; }
for vp in 375x812 1440x900 768x1024 2560x1440 430x932 1024x1366 1366x768 1920x1080; do for part in static flow intro; do run $vp light $part; done; done
for vp in 375x812 1440x900 768x1024 2560x1440; do for part in static flow; do run $vp dark $part; done; run $vp dark intro; done
echo SWEEP-DONE
