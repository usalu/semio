#!/bin/sh
cd "$(dirname "$0")"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c62 "note gis"
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain19 done"
