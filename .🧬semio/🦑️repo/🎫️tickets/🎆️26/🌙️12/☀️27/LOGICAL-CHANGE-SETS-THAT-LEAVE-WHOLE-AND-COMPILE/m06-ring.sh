#!/bin/sh
# usage: m06-ring.sh [--write]. When g1-m06 sends: counts what of its entries since 17:16 went over live's newer texts; with --write lays the stages m06-repair-<n>-stage. Lands nothing.
cd "$(dirname "$0")" || exit 9; L=$HOME/.local/share/semio
exec python3 -I m08-repair.py 17:16 --origin=g1-m06 --saved=$L/m06-would-replace.json --side=$L/m06-way-back-texts/ "$@"
