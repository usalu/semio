#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
G="$T/🗑️generated"
rm -f $G/oe-fixh.done $G/oe-fixh-attempts.txt $G/oe-door9.done $G/oe-door9-attempts.txt
WS=🧰️framework VR_MEMORY=4096 zsh "$T/framework-laws-run.sh" fixh -p semio-framework-job --lib
RUST_BACKTRACE=1 VR_MEMORY=4096 zsh "$T/framework-laws-run.sh" door9 -p semio-s-artifact-process-process3d-editor --test process3d_history_archive_door --test process3d_workpiece_window
