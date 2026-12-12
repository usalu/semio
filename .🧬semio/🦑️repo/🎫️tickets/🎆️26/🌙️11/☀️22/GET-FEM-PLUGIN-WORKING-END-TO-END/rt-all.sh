#!/bin/bash
cd "$(dirname "$0")"; G="$PWD/🗑️generated"
./rt-test.sh 3d "$G/rt3d-cost.log" --test editor_app command_cost
./rt-test.sh 3d "$G/rt3d-full.log" --test editor_app
./rt-test.sh 2d "$G/rt2d-full.log" --test editor_app
echo done > "$G/rt-all.done"
