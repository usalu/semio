#!/bin/sh
# 🧪️ Runs the wfc engine tests (normal profile) or the solver benchmark (solver crates optimized), from the repository root: wfc-engine-bench.sh test|bench <log file>
M='✏️s/🔌️plugins/🀄️wfc/Cargo.toml'
O='profile.dev.package.semio-s-plugin-wfc-engine'
run() { SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "$M" "$@"; }
case $1 in
  test) run -p semio-s-plugin-wfc-engine -p semio-s-plugin-wfc-engine-foundation -p semio-s-plugin-wfc-engine-job -p semio-s-plugin-wfc-engine-kernel -p semio-s-plugin-wfc-engine-lattice -p semio-s-plugin-wfc-engine-oracle -p semio-s-plugin-wfc-engine-solve --lib > "$2" 2>&1 ;;
  bench) run -p semio-s-plugin-wfc-engine-job --lib --config "$O-job.opt-level=3" --config "$O-foundation.opt-level=3" -- --ignored --nocapture --test-threads=1 solver_benchmark > "$2" 2>&1 ;;
  *) echo 'usage: wfc-engine-bench.sh test|bench <log file>' >&2; exit 2 ;;
esac
code=$?
echo "exit $code $(date +%T)"
grep -aE '^bench |^test result|FAILED|panicked|^error' -A3 "$2" | head -80
