#!/bin/bash
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
source "$T/rhe-env.sh"
name="$1"; dir="$2"; shift 2
cd "$R/$dir" || exit 1
cargo "$@" > "$T/🗑️generated/rhe-$name.log" 2>&1
echo "DONE exit=$?" >> "$T/🗑️generated/rhe-$name.log"
