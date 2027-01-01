#!/bin/sh
# 🚦️ one-after-the-other.sh <pid of the securing> <pid of the paused comparison>: lets the comparison go on only when the securing has ended
while kill -0 "$1" 2>/dev/null; do sleep 15; done
kill -CONT "$2" 2>/dev/null && echo "$(date +%T) securing ended, comparison goes on"
