#!/bin/sh
cd "$(dirname "$0")"
while pgrep -f chain16-2026-12-15.sh >/dev/null; do sleep 30; done
echo "$(date +%H:%M) host free, building"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c60 "note gis"
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain17 done"
