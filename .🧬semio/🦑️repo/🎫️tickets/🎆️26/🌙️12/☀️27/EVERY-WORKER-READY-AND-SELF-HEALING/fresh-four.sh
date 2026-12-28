#!/bin/bash
# The work of the last days on the four machines whose sync is nearest to its limit (and may fall silent): what was changed since the last full backup and is not in the store. Reading only, one after the other.
D="$(cd "$(dirname "$0")" && pwd)"; O="$D/🗑️generated/unsealed-backup.txt"
r(){ nice -n 10 python3 -u -I "$D/fresh-from.py" "$1" "$2" >> "$O" 2>&1; echo "$(date +%T) $1 fresh exit $?" >> "$O"; }
r g1-m11 "2026-12-27 12:00"; r g1-m18 "2026-12-27 12:00"; r g1-m03 "2026-12-26 12:00"; r g1-m22 "2026-12-28 04:00"
