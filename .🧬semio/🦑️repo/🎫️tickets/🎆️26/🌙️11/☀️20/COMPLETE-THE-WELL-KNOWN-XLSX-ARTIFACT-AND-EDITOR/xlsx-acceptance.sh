#!/bin/zsh
# 🧾 Reproducible XLSX editor acceptance: native gates through `repo run`, the artifact-acceptance contract test, then both browser journeys in en and de against a served S shell.
# Usage: xlsx-acceptance.sh <serve-url> [step...]   e.g. xlsx-acceptance.sh http://127.0.0.1:6072/            (every step)
#                                                       xlsx-acceptance.sh http://127.0.0.1:6072/ journey-en  (one step, earlier results kept)
#        xlsx-acceptance.sh --verdict                  (only judge the recorded statuses)
# Selected steps return their own status. A full run or --verdict requires every recorded step to have passed.
T=${0:A:h}; R=/Users/ueli/Documents/semio
BUN=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
O=$T/🗑️generated/acceptance; mkdir -p $O; touch $O/status.tsv
STEPS=(gate-rs-check gate-rs-test gate-rs-quick gate-rs-sqlite gate-ts-check gate-ts-test contract journey-en journey-de features-en features-de revert-en revert-de history-en history-de clipboard-en clipboard-de)
admit() { print -r -- "repo capacity run --memory=\${E2E_MEMORY:-1536} --lang=en -- $*"; }  # 🛂️ the host warden ends a browser without a capacity grant (reason unadmitted), so every browser step runs admitted
guard() { MIN_DISK_GIB=${MIN_DISK_GIB:-15} ABORT_DISK_GIB=${ABORT_DISK_GIB:-10} $T/claude-resource-guard.sh "$@"; }
command_of() {
  case $1 in
    gate-rs-check) print -r -- "repo run @semio-tech/stdio-xlsx-rs:check --lang=en" ;;
    gate-rs-test) print -r -- "repo run @semio-tech/stdio-xlsx-rs:test --lang=en" ;;
    gate-rs-quick) print -r -- "SEMIO_TEST_LEVEL=quick repo run @semio-tech/stdio-xlsx-rs:test --lang=en" ;;
    gate-rs-sqlite) print -r -- "repo run @semio-tech/stdio-xlsx-rs:test-snapshot-sqlite --lang=en" ;;
    gate-ts-check) print -r -- "repo run @semio-tech/stdio-xlsx:check --lang=en" ;;
    gate-ts-test) print -r -- "repo run @semio-tech/stdio-xlsx:test --lang=en" ;;
    contract) print -r -- "repo test-file ✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🧪️contract/🟦️.ts" ;;
    journey-en) admit $BUN $T/e2e-journey.ts en $SERVE ;;
    journey-de) admit $BUN $T/e2e-journey.ts de $SERVE ;;
    features-en) admit $BUN $T/e2e-features.ts en $SERVE ;;
    revert-en) admit $BUN $T/e2e-revert.ts en $SERVE ;;
    revert-de) admit $BUN $T/e2e-revert.ts de $SERVE ;;
    history-en) admit $BUN $T/e2e-history.ts en $SERVE ;;
    history-de) admit $BUN $T/e2e-history.ts de $SERVE ;;
    clipboard-en) admit $BUN $T/e2e-clipboard.ts en $SERVE ;;
    clipboard-de) admit $BUN $T/e2e-clipboard.ts de $SERVE ;;
    features-de) admit $BUN $T/e2e-features.ts de $SERVE ;;
  esac
}
step() {
  local name=$1 cmd=$(command_of $1)
  [ -n "$cmd" ] || { print -r -- "[acceptance] unknown step $name"; return 2; }
  (cd $R && eval "$cmd") > $O/$name.log 2>&1; local code=$?
  grep -v "^$name	" $O/status.tsv > $O/status.tmp; print -r -- "$name	$code	$(date '+%Y-%m-%dT%H:%M:%S')	$cmd" >> $O/status.tmp; mv $O/status.tmp $O/status.tsv
  print -r -- "[acceptance] $name exit=$code"
  return $code
}
if [ "$1" != "--verdict" ]; then
  SERVE=${1:?serve url required}; shift
  if (( $# )); then
    result=0
    for s in "$@"; do step "$s" || result=$?; done
    exit $result
  fi
  for s in $STEPS; do step "$s"; done
fi
failed=0
for s in $STEPS; do
  code=$(awk -F'\t' -v s=$s '$1==s{print $2}' $O/status.tsv)
  [ "$code" = 0 ] || { print -r -- "[acceptance] FAILED or missing: $s (${code:-never ran})"; failed=1; }
done
print -r -- "[acceptance] overall exit=$failed"
exit $failed
