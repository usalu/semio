#!/bin/sh
# 🧪️ Test runner of the rehearsal (after `python3 -I rehearse.py`): suites.sh prepare | run all|base [seconds] | report
# Every test process runs inside a copy with cargo, rustc, repo and tsc replaced by failing stubs, under its own time limit, four at a time.
# `run` is resumable: repeat it until nothing is waiting; `rm -r $REHEARSAL/results` starts over.
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; export REHEARSAL="${REHEARSAL:-/private/tmp/claude-501/s/646697236898/scratchpad/rehearsal}"
case "$REHEARSAL" in */scratchpad/*) ;; *) echo "refusing working area $REHEARSAL"; exit 1;; esac
case "$1" in
  prepare)
    W="$REHEARSAL"; mkdir -p "$W/shim" "$W/tmp" "$W/vl" "$W/results"
    for n in cargo rustc repo tsc wasm-pack wasm-bindgen nx wasm-opt; do printf '#!/bin/sh\necho "blocked by rehearsal: %s $*" >>"%s/blocked.log"\nexit 97\n' "$n" "$W" > "$W/shim/$n"; chmod +x "$W/shim/$n"; done
    export PATH="$W/shim:$PATH" TMPDIR="$W/tmp" SEMIO_MACHINE_STATE_DIRECTORY="$W/state" SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
    for side in base all; do [ -d "$W/$side/.git" ] || git -C "$W/$side" init -q; done
    cd "$W/all" || exit 1; : > "$W/vl/configs"
    export SEMIO_VITEST_POLICY="{\"version\":1,\"cwd\":\"$W/all\",\"toolPath\":\"$W/all/node_modules/vitest/vitest.mjs\",\"runtime\":\"node\",\"coverageRuntime\":\"node\",\"cacheRoot\":\"$W/vitest-cache\",\"coverageDirectory\":\"$W/vitest-coverage\",\"budgetMs\":45000,\"maxWorkers\":1}"
    i=0; grep -rlE 'from .vitest/config.' 🧰️framework ✏️s 🌎️hub '--include=*.ts' '--exclude-dir=node_modules' | grep -v 'test-file\|build-tooling' | while read -r C; do
      i=$((i+1)); echo "$i $C" >> "$W/vl/configs"
      SEMIO_TEST_LEVEL=exhaustive perl -e 'alarm 40; exec @ARGV' node node_modules/vitest/vitest.mjs list --filesOnly --configLoader native --config "$C" > "$W/vl/$i.exhaustive" 2>&1
      case "$C" in *renderer*targets/⚛️react*|*targets/⚛️react/🧪️tests*) for v in SEMIO_INCLUDE_BACKBONE_WORKER SEMIO_INCLUDE_AGENT_BRIDGE; do env $v=1 SEMIO_TEST_LEVEL=exhaustive perl -e 'alarm 40; exec @ARGV' node node_modules/vitest/vitest.mjs list --filesOnly --configLoader native --config "$C" > "$W/vl/$i.$v" 2>&1; done;; esac
    done
    perl -e 'alarm 170; exec @ARGV' python3 -I "$HERE/discover.py" --work "$W";;
  run) exec python3 -I "$HERE/runner.py" "$2" "${3:-50}";;
  report) exec python3 -I "$HERE/summary.py";;
  *) echo "usage: suites.sh prepare | run all|base [seconds] | report"; exit 2;;
esac
