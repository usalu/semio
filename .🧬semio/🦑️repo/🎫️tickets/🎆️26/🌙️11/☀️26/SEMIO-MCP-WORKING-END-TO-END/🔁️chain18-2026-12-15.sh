#!/bin/sh
cd "$(dirname "$0")"
while pgrep -f chain17-2026-12-15.sh >/dev/null; do sleep 30; done
for a in 1 2 3; do
 (cd /Users/ueli/Documents/semio && SEMIO_REPO_SEAL=promote repo cache status >/dev/null 2>&1)
 l=$(cd /Users/ueli/Documents/semio && repo capacity status 2>&1 | grep -a "Last promotion")
 echo "$(date +%H:%M) $l"
 echo "$l" | grep -q "promoted" && break
done
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c61 note
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e"
echo "$(date +%H:%M) chain18 done"
