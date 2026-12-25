#!/bin/zsh
# ⏸️ Pauses or continues the `repo dev mcp stdio` gateways of this Mac's Claude sessions while frozen builds run: they build the semio app from the
# live tree and their graph service can replace the build store (blocker g1-m20-541). Nothing is ended. Usage: pause-gateways.sh pause|continue
[[ $1 == pause || $1 == continue ]] || { echo "pause|continue"; exit 1; }
signal=${${1/pause/STOP}/continue/CONT}
family(){ echo $1; for child in $(pgrep -P $1); do family $child; done; }
roots=($(ps -axwwo pid=,command= | python3 -c '
import sys
for line in sys.stdin.buffer.read().decode("utf-8","replace").splitlines():
    pid,command=line.split(None,1)
    if command.split()[0].split("/")[-1] == "repo" and " dev mcp stdio" in command: print(pid)'))
for root in $roots; do for process in $(family $root); do kill -$signal $process 2>/dev/null; done; done
echo "$1: ${#roots} gateways"
