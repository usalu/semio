#!/bin/sh
# 🔁️ Ends this ticket's running central build and starts the next one: cycle.sh <number> check|test [crate …]. Summary in 🗑️generated/check-summary-<number>.txt.
T=$(cd "$(dirname "$0")" && pwd); N=$1; shift
for p in $(pgrep -f 'repo --language=en cargo --store=shared --configuration=prototype'); do ps -o command= -p "$p" | grep -q 'layout/Cargo.toml' && kill -INT "$p"; done
i=0; while pgrep -f 'cargo (check|test) .*semio-s-artifact-layout' >/dev/null && [ $i -lt 40 ]; do sleep 1; i=$((i+1)); done
OUT="$T/🗑️generated/check-summary-$N.txt"; rm -f "$OUT"; sh "$T/central-build.sh" "$@" > "$OUT.part" 2>&1; mv "$OUT.part" "$OUT"
L=$(readlink "$T/🗑️generated/central-latest.log"); echo "run $N: $(head -1 "$OUT")"; grep -aoE 'could not compile `[^`]+`' "$L" | sort -u; python3 -I "$T/errors.py" "$L" | cut -c1-260 | tail -120; grep '^passed' "$OUT"
