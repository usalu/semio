#!/bin/sh
# 🧭 waits for the gateway build (pid $1), runs the note flows on it, then rebuilds the note and gis components one after another and runs the gis inference flows
G=🗑️generated
while kill -0 $1 2>/dev/null; do sleep 15; done
echo "$(date +%H:%M) gateway build $1 ended: $(grep -a 'ended with exit code' $G/gw-build-handback2.txt | tail -1 | cut -c1-60)"
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export"
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c35 "note gis"
sh 🔁️chain9-2026-12-13.sh "framework-capability e2e-fast e2e"
echo "$(date +%H:%M) chain10 done"
