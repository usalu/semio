#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
G="$T/🗑️generated"
rm -f $G/oe-fin1.done $G/oe-fin1-attempts.txt $G/oe-fin2.done $G/oe-fin2-attempts.txt
RUST_BACKTRACE=1 VR_MEMORY=4096 zsh "$T/framework-laws-run.sh" fin1 -p semio-s-artifact-process-process3d-editor --test process3d_history_archive_door --test process3d_workpiece_window
WS=🧰️framework VR_MEMORY=4096 zsh "$T/framework-laws-run.sh" fin2 -p semio-framework-job --lib
