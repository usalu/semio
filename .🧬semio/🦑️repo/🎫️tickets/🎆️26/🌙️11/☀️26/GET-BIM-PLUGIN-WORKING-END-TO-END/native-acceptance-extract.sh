#!/bin/sh
# 🔎 Read-only acceptance extraction from the native desktop log: prints trace evidence, computes line-aligned byte intervals and runs the census per window generation.
set -eu
LOG="${1:?usage: native-acceptance-extract.sh <native.log>}"
HERE="$(cd "$(dirname "$0")" && pwd -P)"
ROOT="${SEMIO_ROOT:-/Users/ueli/Documents/semio}"
CENSUS="$HERE/native-family-census.py"
export SEMIO_MACHINE_STATE_DIRECTORY="$ROOT/.cache"

SESSION_LINE=$(grep -b -F -m1 '[TRACE] wgpu-shell session example {"exampleId":"house"' "$LOG" || true)
if [ -z "$SESSION_LINE" ]; then
  echo "PENDING no House selection trace in $LOG"
  exit 1
fi
SESSION_OFF=$(printf '%s\n' "$SESSION_LINE" | cut -d: -f1)
echo "== selection offset=$SESSION_OFF"
printf '%s\n' "$SESSION_LINE" | cut -d: -f2- | cut -c1-200

echo "== world3d surfaces"
SURFACES=$(grep -o 'world3d surface=[^ ]*' "$LOG" | sed 's/^world3d surface=//' | sort -u || true)
printf '%s\n' "$SURFACES"
SURFACE_COUNT=$(printf '%s\n' "$SURFACES" | grep -c . || true)
if [ "${SURFACE:-}" = "" ]; then
  if [ "$SURFACE_COUNT" -ne 1 ]; then echo "FAIL expected exactly one surface id, set SURFACE=<id>"; exit 1; fi
  SURFACE=$SURFACES
fi

echo "== window ingress"
INGRESS=$(grep -b -E 'ui-doc ingress window=[^ ]+ generation=[0-9]+' "$LOG" || true)
printf '%s\n' "$INGRESS" | cut -c1-200
N=$(printf '%s\n' "$INGRESS" | grep -c . || true)
if [ "$N" -lt 1 ]; then echo "PENDING no ui-doc ingress yet"; exit 1; fi
FIRST=$(printf '%s\n' "$INGRESS" | sed -n 1p)
W1=$(printf '%s\n' "$FIRST" | sed -E 's/.*ui-doc ingress window=([^ ]+) generation=([0-9]+).*/\1/')
G1=$(printf '%s\n' "$FIRST" | sed -E 's/.*ui-doc ingress window=([^ ]+) generation=([0-9]+).*/\2/')

SIZE=$(wc -c < "$LOG" | tr -d ' ')
LAST_BYTE=$(tail -c1 "$LOG" | od -An -c | tr -d ' ')
if [ "$LAST_BYTE" = '\n' ]; then
  END=$SIZE
else
  END=$((SIZE - $(tail -n1 "$LOG" | wc -c | tr -d ' ')))
fi

echo "== faults"
printf 'faultLines=%s\n' "$(grep -c -E 'ui-doc (resource|reconcile|page) fault|panicked at' "$LOG" || true)"

census() {
  set +e
  OUT=$(cd "$ROOT" && repo tools exec --light python -- "$CENSUS" "$LOG" --surface "$SURFACE" --window "$2" --generation "$3" --start-byte "$4" --end-byte "$5" 2>&1)
  RC=$?
  set -e
  echo "== $1 window=$2 generation=$3 bytes=[$4,$5) exit=$RC"
  printf '%s\n' "$OUT" | grep -E '"(houseSelected|censusPass|pageDrainPass|nativeEndToEndPass|faultCount|verifiedLanes|pendingRequests)"' || printf '%s\n' "$OUT" | tail -n 5
  return "$RC"
}

FAIL=0
if [ "$N" -ge 2 ]; then
  SECOND=$(printf '%s\n' "$INGRESS" | sed -n 2p)
  OFF2=$(printf '%s\n' "$SECOND" | cut -d: -f1)
  W2=$(printf '%s\n' "$SECOND" | sed -E 's/^[0-9]+:.*ui-doc ingress window=([^ ]+) generation=([0-9]+).*/\1/')
  G2=$(printf '%s\n' "$SECOND" | sed -E 's/^[0-9]+:.*ui-doc ingress window=([^ ]+) generation=([0-9]+).*/\2/')
  census initial "$W1" "$G1" "$SESSION_OFF" "$OFF2" || FAIL=1
  census reopened "$W2" "$G2" "$SESSION_OFF" "$END" || FAIL=1
else
  census initial "$W1" "$G1" "$SESSION_OFF" "$END" || FAIL=1
  echo "PENDING reopened window not observed yet"
  [ "$FAIL" -eq 0 ] && exit 3
fi
exit "$FAIL"
