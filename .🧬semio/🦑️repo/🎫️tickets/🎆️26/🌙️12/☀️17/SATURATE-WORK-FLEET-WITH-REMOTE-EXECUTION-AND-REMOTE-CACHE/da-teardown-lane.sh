#!/bin/sh
cd /Users/ueli/Documents/semio
for d in $(mount | grep "cache/compiler/darwin" | awk '{print $1}' | sed 's/s[0-9]*$//' | sort -u); do diskutil eject force "$d"; done
rm -rf .cache/compiler/darwin/parent .cache/compiler/darwin/parent-* .cache/compiler/darwin/.native-birth-*.jsonl
rm -f ~/.semio-host-commitments/763afba2-f090-4ed2-80ab-48d142985040.json
ls -la .cache/compiler/darwin
