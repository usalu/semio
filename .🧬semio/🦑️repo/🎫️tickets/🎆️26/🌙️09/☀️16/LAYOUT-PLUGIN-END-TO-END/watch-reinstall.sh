#!/bin/sh
# Waits for the running repo reinstall (pid 26375) to finish and records the outcome.
out="$(dirname "$0")/🗑️generated/claude-1214/watch.log"
while kill -0 26375 2>/dev/null; do sleep 30; done
date >> "$out"
cat "$HOME/.local/share/semio/repo/current.json" >> "$out"
ls -la "$HOME/.local/bin/repo" "$HOME/.local/share/semio/repo/g" >> "$out"
tail -c 600 "$HOME/.local/share/semio/repo/reinstall-last.json" >> "$out"
