#!/bin/zsh
# 🧪 Runs the EN 1991 Rust tests in batches, one cargo run at a time: en1991-test-run.sh [batch ...]; default: all five batches (checks scene surfaces wiring lead). Extra cargo flags: SEMIO_TEST_ARGS.
R="${0:A:h}"; while [[ ! -f "$R/CLAUDE.md" ]]; do R="${R:h}"; done
OUT="${0:A:h}/🗑️generated"; mkdir -p "$OUT"
cd "$R/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991" || exit 1
typeset -A BATCH=(
  checks "checks inferences inferences-oracle-wiring inferences-rail-silo"
  scene "scene scene-fields scene-members-projection"
  surfaces "editor viewer"
  wiring "examples io mutations"
  lead ""
)
FAILED=0
(( $# )) || set -- checks scene surfaces wiring lead
for b in "$@"; do
  P=(); for c in ${=BATCH[$b]}; do P+=(-p "semio-s-artifact-norm-en1991-$c"); done
  [[ $b == lead ]] && P=(-p semio-s-artifact-norm-en1991)
  repo capacity run --memory=${MEMORY:-1700} --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=${PARALLELISM:-4} --language=en -- test --all-targets --locked --no-fail-fast $P ${=SEMIO_TEST_ARGS} > "$OUT/en1991-test-$b.txt" 2>&1
  code=$?; (( code )) && FAILED=1
  echo "$b exit $code; $(grep -E '^test result' "$OUT/en1991-test-$b.txt" | awk '{p+=$4; f+=$6; i+=$8} END {print p+0" passed, "f+0" failed, "i+0" ignored"}')"
done
exit $FAILED
