#!/usr/bin/env bash
# 🔬 Sends SIGUSR1 to the sampled inferior every INTERVAL seconds after DELAY until it is gone. Usage: im12-kick.sh <pidfile> <delay> <interval>
until [ -s "$1" ]; do sleep 0.2; done
pid=$(cat "$1"); sleep "$2"
while kill -0 "$pid" 2>/dev/null; do kill -USR1 "$pid"; echo "kick $? $(date +%T.%N)" >> "$1.log"; sleep "$3"; done
