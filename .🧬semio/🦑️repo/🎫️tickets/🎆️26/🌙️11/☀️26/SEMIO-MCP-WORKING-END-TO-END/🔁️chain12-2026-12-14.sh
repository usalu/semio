#!/bin/sh
# 🧭 waits for chain11, rebuilds the gateway with the frozen-scalar and retirement fixes, then reruns the note and e2e flows
G=🗑️generated
while pgrep -f chain11-2026-12-14.sh >/dev/null; do sleep 20; done
cd /Users/ueli/Documents/semio; env -u SEMIO_REPO_SEAL repo run @semio-tech/framework-os-mcp-rs:build > "$OLDPWD/$G/gw-build-c47.txt" 2>&1; r=$?; cd "$OLDPWD"
echo "$(date +%H:%M) gateway build exit $r"
[ $r -eq 0 ] || exit $r
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e"
echo "$(date +%H:%M) chain12 done"
