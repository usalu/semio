#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
G="$T/🗑️generated"
while [ ! -f $G/oe-door9.done ]; do sleep 20; done
rm -f $G/oe-fixi.done $G/oe-fixi-attempts.txt
WS=🧰️framework VR_MEMORY=4096 zsh "$T/framework-laws-run.sh" fixi -p semio-framework-job --lib
