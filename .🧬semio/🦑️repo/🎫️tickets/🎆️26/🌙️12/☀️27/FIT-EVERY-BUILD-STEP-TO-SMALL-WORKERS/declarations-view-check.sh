#!/bin/zsh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
# 🔬️ Checks sources through a declarations view: files loaded, peak, time and errors. usage: declarations-view-check.sh <source>... (repository root); OPEN_FILES=source reads files with open exports as sources.
T=${0:A:h}; V=$HOME/.local/share/semio/bounded-mirrors/declarations-view-$$; B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
repo capacity run --memory=${VIEW_MEMORY:-512} --language=en -- "$T/no-write-to-live.sh" nice -n 5 $B $T/declarations-view.mjs $V $@ 2>&1 | grep -E "^view|rror"
python3 -I $T/../FAST-LANDINGS-AND-TESTS/bounded.py --memory=${CHECK_MEMORY:-900} --minutes=10 -- /usr/bin/time -l /usr/bin/env GOMEMLIMIT=${CHECK_HEAP:-700}MiB node_modules/@typescript/typescript-darwin-arm64/lib/tsc -p $V/check.json --checkers 1 --extendedDiagnostics > $V.log 2>&1; echo "exit $?"
grep -E "^Files:|Total time|peak memory|ENDED" $V.log | cut -c1-120; echo "errors: $(grep -c 'error TS' $V.log)"; grep "error TS" $V.log | sed "s#.*bounded-mirrors/##" | cut -c1-260 | head -${SHOW:-12}; rm -rf $V; mv $V.log $T/🗑️generated/declarations-view.log
