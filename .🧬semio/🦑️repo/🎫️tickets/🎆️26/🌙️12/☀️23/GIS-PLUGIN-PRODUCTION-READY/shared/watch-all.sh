#!/bin/sh
# 🌙️ Usage: watch-all.sh [hours]; ends once every queued GIS build has finished, then prints one summary of all logs.
here="$(cd "$(dirname "$0")" && pwd)"
end=$(( $(date +%s) + ${1:-20} * 3600 ))
while [ "$(date +%s)" -lt "$end" ] && pgrep -f 'GIS-PLUGIN-PRODUCTION-READY/shared/gis-(tests|cargo)\.sh' > /dev/null; do sleep 60; done
sh "$here/watch-tests.sh" 0
