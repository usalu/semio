#!/bin/zsh
# 🔗️ Builds the four extension components natively after the hub build pid $1 exits.
T=${0:A:h}
while kill -0 $1 2>/dev/null; do sleep 20; done
for e in robotic metal wood concrete; do
  "$T/hub-native.sh" process-extension-$e > "$T/🗑️generated/d14-hub-$e.txt" 2>&1; echo "$e rc=$?" >> "$T/🗑️generated/d14-ext-status.txt"
done
