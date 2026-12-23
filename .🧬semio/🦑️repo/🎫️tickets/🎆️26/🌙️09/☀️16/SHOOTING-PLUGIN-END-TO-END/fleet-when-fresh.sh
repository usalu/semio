#!/bin/sh
# 🛰️ Sends one operation to an idle fleet machine, taking turns with every other session of this machine. Usage: fleet-when-fresh.sh <log name> <minutes, unused> <fleet run arguments>
T="$(cd "$(dirname "$0")" && pwd)"
L="$T/🗑️generated/fleet/$1.log"
shift 2
mkdir -p "$T/🗑️generated/fleet"
python3 "$T/../../../🌙️12/☀️23/COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS/fleet-turns.py" --language=en "$@" > "$L" 2>&1
code=$?
echo "exit $code"
grep -aE -A8 "^error(\[E|:)" "$L" | cut -c1-260 | head -60
tail -3 "$L" | cut -c1-300
exit $code
