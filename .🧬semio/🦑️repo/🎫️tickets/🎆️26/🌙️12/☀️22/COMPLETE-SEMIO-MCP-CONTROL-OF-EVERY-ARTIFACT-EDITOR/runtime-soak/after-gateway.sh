#!/bin/sh
# Kill run and 50-edit soak on one verified gateway/model set: sh after-gateway.sh <gateway> <models location json> <catalog folder>.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
G="${T#$PWD/}/🗑️generated/runtime/soak"
export SOAK_MODELS="$2" SOAK_CATALOG="$3"
mkdir -p "$G"; cp "$1" "$G/gateway" || exit 1
echo "gateway $(stat -f '%Sm' "$G/gateway") models $2"
grep -qa "document.history-shortened" "$G/gateway" || echo "WARNING: this gateway does not hold the storage guard"
echo "=== kill run"; node "$S/kill.mjs" "$PWD/$G/kill" "$G/gateway"; echo "kill exit $?"
echo "=== soak"; node "$S/soak.mjs" "$PWD/$G/run2" "$G/gateway" 50 3; echo "soak exit $?"
