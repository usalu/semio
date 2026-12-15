#!/bin/sh
# 🧭 builds the gateway alone, runs the note flows on it if it succeeded, then rebuilds note and gis and runs the capability, inference and e2e flows
G=🗑️generated
cd /Users/ueli/Documents/semio; env -u SEMIO_REPO_SEAL repo run @semio-tech/framework-os-mcp-rs:build > "$OLDPWD/$G/gw-build-c36.txt" 2>&1; r=$?; cd "$OLDPWD"
echo "$(date +%H:%M) gateway build exit $r"
[ $r -eq 0 ] || exit $r
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c36 "note gis"
sh 🔁️chain9-2026-12-13.sh "framework-capability e2e-fast e2e"
echo "$(date +%H:%M) chain11 done"
