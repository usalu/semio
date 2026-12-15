#!/bin/sh
cd "$(dirname "$0")"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c56 gis
tail -1 🗑️generated/c25-queue.txt
while pgrep -f chain13-2026-12-14.sh >/dev/null; do sleep 20; done
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain14 done"
