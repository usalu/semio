#!/bin/sh
cd "$(dirname "$0")" || exit 1
G="${SWEEP_OUT:?}"; mkdir -p "$G"
for o in "$@"; do bun sweep-plan.ts "$o" sweep > "$G/$o.sweep.out" 2>&1; done
