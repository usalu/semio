#!/bin/sh
# Kill run and 50-edit soak on one verified gateway/model set: sh after-gateway.sh <gateway> <models location json> <catalog folder>.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
G="${T#$PWD/}/🗑️generated/runtime/soak"
export SOAK_MODELS="$2" SOAK_CATALOG="$3"
mkdir -p "$G"
echo "gateway $1 $(stat -f %Sm "$1") models $2"
grep -qa "document.history-shortened" "$1" || echo "WARNING: this gateway does not hold the storage guard"
echo "=== kill run"; node "$S/kill.mjs" "$PWD/$G/kill" "$1"; echo "kill exit $?"
echo "=== soak"; node "$S/soak.mjs" "$PWD/$G/run2" "$1" 50 3; echo "soak exit $?"
