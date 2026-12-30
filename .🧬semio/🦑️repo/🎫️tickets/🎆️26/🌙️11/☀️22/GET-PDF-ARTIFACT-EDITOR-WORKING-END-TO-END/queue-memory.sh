#!/bin/sh
# 📋️ The memory probe of every phase, after `queue-old-modules.sh` finished.
T=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
while pgrep -f "queue-old-modules.sh" >/dev/null; do sleep 15; done
sh "$T/run-one.sh" mem-vmmap probe-memory boot small long
echo MEMORY-DONE
