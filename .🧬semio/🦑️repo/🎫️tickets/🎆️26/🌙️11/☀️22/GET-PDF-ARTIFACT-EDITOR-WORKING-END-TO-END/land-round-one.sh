#!/bin/sh
# 🛬️ Lands wave 4 with its diagnostic, checks the schema index the patch brings along, then queues the engine build first in the gate. Run it only after the session that compiles the live tree has given its go: land-round-one.sh
# The schema catalogs are documentation: regenerate them after the build with `repo schema generate` and `repo schema docs`.
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; cd "$T/../../../../../../.." || exit 1; G="$T/🗑️generated"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea"
step() { name="$1"; shift; echo "$(date +%H:%M:%S) $name"; "$@" > "$G/land-$name.log" 2>&1 || { echo "FAILED $name"; tail -15 "$G/land-$name.log" | cut -c1-300; exit 1; }; }
[ "$1" = landed ] || { step check python3 "$T/WAVE-4/integrated/land-wave4.py" check; step apply python3 "$T/WAVE-4/integrated/land-wave4.py" apply; }
step schema-index repo tools exec --light bun -- "$T/check-schema-index.ts"
echo "$(date +%H:%M:%S) landed, engine build queued"
CARGO_GATE_PRIORITY=0 sh "$T/gate-run.sh" pdf-slim sh "$T/wasm-slim.sh" semio-hub-stdio-pdf-1-7-editor-prototype-component shared
echo "$(date +%H:%M:%S) engine build ended with $?"
