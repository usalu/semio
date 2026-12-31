#!/bin/sh
# usage: switch-day-cases.sh [--dry] [--stage=<name>] [--case=<name>] [--full-clocks] ; runs switch-day-cases.ts with the pinned bun at low priority, without any repo command.
C="$(cd "$(dirname "$0")" && pwd)"; R="${C%/.🧬semio/*}"; for B in "$R"/.cache/b/t/m/bun/*/bun; do exec nice -n 10 "$B" "$C/switch-day-cases.ts" "$@"; done
