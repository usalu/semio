#!/bin/sh
set -eu
b=/bin/busybox
trap '$b poweroff -f' EXIT
$b mkdir -p /proc /sys /tmp /dev /home/fixture
$b mount -t proc proc /proc
$b mount -t sysfs sysfs /sys
if ! test -c /dev/null; then $b mount -t devtmpfs devtmpfs /dev; fi
cd /w
export HOME=/home/fixture PATH=/bin REPO_ROOT=/w SEMIO_WORKSPACE_ROOT=/w SEMIO_HOST_CAPACITY_DIRECTORY=/gate SEMIO_REPO_PROFILE=1 SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES=512
/initialize --init /gate
printf 'KERNEL '; $b uname -smr
for lang in en de; do
  /repo --repo /w --lang="$lang" tools verify go >/tmp/out 2>/tmp/trace &
  child=$!
  for tick in $($b seq 1 70); do
    test -n "$($b find /gate/queue -name '*.json' 2>/dev/null)" && break
    $b sleep 0.1
  done
  test -n "$($b find /gate/queue -name '*.json')"
  if test "$lang" = en; then
    $b timeout -s TERM 4 /repo --repo /w --lang=en capacity status --json >/tmp/status 2>/tmp/status.err || true
    echo STATUS
    $b cat /tmp/status /tmp/status.err
    echo END_STATUS
    $b cat /gate/queue/*.json; echo
  fi
  for tick in $($b seq 1 60); do
    $b grep -Eq 'Waiting for host capacity|Warte auf Hostkapazität' /tmp/trace && break
    $b sleep 0.1
  done
  $b kill -INT "$child"
  status=0; wait "$child" || status=$?
  echo "CANCEL $lang $status"
  $b cat /tmp/trace
  test "$status" = 130
  $b grep -q tools.verify.native-version.served /tmp/trace
  if $b grep -Eq 'tools.verify.native-version.probe|door.runtime' /tmp/trace; then exit 1; fi
  test -z "$($b find /gate/queue /gate/grants -name '*.json')"
  test ! -f /tmp/probes
done
echo LINUX_PUBLIC_GO_CANCEL_PASS
