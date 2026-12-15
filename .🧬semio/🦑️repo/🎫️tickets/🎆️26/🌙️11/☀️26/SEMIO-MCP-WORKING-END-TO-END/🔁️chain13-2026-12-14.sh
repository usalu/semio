#!/bin/sh
# 🧭 after chain12, rebuilds the gateway (retirement, actor-failure, cancel fixes) and gis (cancel-aware fold), then reruns every semio MCP flow
G=🗑️generated
for a in 1 2 3 4 5 6; do
 while pgrep -f "repo run repo-mcp:install" >/dev/null; do sleep 20; done
 cd /Users/ueli/Documents/semio; env -u SEMIO_REPO_SEAL repo run @semio-tech/framework-os-mcp-rs:build > "$OLDPWD/$G/gw-build-c48.txt" 2>&1; r=$?; cd "$OLDPWD"
 [ $r -eq 0 ] && break
 grep -aq "error\[E" "$G/gw-build-c48.txt" && break
 grep -aqE "HostCapacityRefused|CargoLockRefused|project graph could not be read|Bundle failed|Cannot find module|Failed to process project graph|implementation moved" "$G/gw-build-c48.txt" || break
 echo "$(date +%H:%M) gateway build attempt $a refused on capacity or a transient lock, retrying"
done
echo "$(date +%H:%M) gateway build exit $r"
[ $r -eq 0 ] || exit $r
env -u SEMIO_REPO_SEAL sh 🐚️build-components.sh c48 gis
sh 🔁️chain9-2026-12-13.sh "validate note-actions note-export framework-capability e2e-fast e2e no-artifact surface gaps"
echo "$(date +%H:%M) chain13 done"
