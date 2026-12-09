#!/bin/sh
# Smoke contract of the native `repo capacity run`; usage: capacity-native-smoke.sh <repo-binary>
R=${1:?repo binary}
export SEMIO_REPO_PROFILE=1
fail(){ echo "FAIL: $*"; exit 1; }
retry(){ n=0; while :; do "$@"; rc=$?; [ $rc -eq 75 ] && [ $n -lt 8 ] || return $rc; n=$((n+1)); done; }
out=$(retry $R capacity run --memory=1024 -- true 2>&1); rc=$?
[ $rc -eq 0 ] || fail "true rc=$rc"
echo "$out" | grep -q "door.runtime" && fail "bun door started"
echo "$out" | grep -q "capacity.native.declined" && fail "native declined"
unset SEMIO_REPO_PROFILE
retry $R capacity run --memory=512 -- sh -c 'exit 7' >/dev/null 2>&1; [ $? -eq 7 ] || fail "exit passthrough"
g=$($R capacity run --memory=512 -- sh -c 'echo $SEMIO_HOST_CAPACITY_GRANT' 2>/dev/null | tail -1); [ -n "$g" ] || fail "grant env missing"
$R capacity run --memory=512 -- sh -c 'sleep 30' >/dev/null 2>&1 & p=$!
sleep 3; kill -INT $p; wait $p; [ $? -eq 130 ] || fail "SIGINT not 130"
echo OK
