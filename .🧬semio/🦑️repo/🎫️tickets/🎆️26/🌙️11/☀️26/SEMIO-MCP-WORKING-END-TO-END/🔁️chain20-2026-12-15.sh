#!/bin/sh
cd "$(dirname "$0")"
while pgrep -f "build-retry.sh semio-hub-gis-component" >/dev/null; do sleep 30; done
pkill -f chain19-2026-12-15.sh; pkill -f chain9-2026-12-13.sh; pkill -f probe-flow.py
echo "$(date +%H:%M) gis: $(tail -1 🗑️generated/c25-queue.txt)"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c63 note
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain20 done"
