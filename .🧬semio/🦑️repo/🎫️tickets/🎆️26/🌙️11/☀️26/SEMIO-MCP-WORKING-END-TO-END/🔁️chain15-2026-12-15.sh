#!/bin/sh
cd "$(dirname "$0")"
while pgrep -f "build-components.sh c56" >/dev/null; do sleep 20; done
tail -1 🗑️generated/c25-queue.txt
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c57 note
tail -1 🗑️generated/c25-queue.txt
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain15 done"
