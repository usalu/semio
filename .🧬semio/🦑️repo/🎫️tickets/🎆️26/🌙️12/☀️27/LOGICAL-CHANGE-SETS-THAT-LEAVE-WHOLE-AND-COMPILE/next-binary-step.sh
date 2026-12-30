#!/bin/zsh
# usage: next-binary-step.sh <stage> <log folder> <compile|tiers|refresh|history|engine-1|engine-2|typecheck>; one hub slot, ended after 25 minutes.
STAGE=$1 LOGS=$2 STEP=$3; T=${0:A:h}; SW="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"; code=0; SECONDS=0
S=$HOME/.local/share/semio/$STAGE
run() { local log=$LOGS/$STEP-$1.log; shift; (( SECONDS < 1500 )) || { echo "not run, no time left: $log"; code=3; return; }; CAP_SECONDS=$(( 1500 - SECONDS )) zsh $T/next-binary-run.sh $log "$@" || code=$?; }
cargo() { local name=$1 configuration=$2; shift 2; run $name repo stage cargo $S --store=shared --configuration=$configuration -- test --locked --no-fail-fast "$@"; }
packages() { local p; for p in "$@"; do print -r -- -p; print -r -- semio-framework-replica-$p; done; }
half() { python3 -I -c 'import re,sys
names=re.findall(r"#\[test\]\s*(?:#\[[^\n]*\]\s*)*fn (\w+)",open(sys.argv[1],encoding="utf8").read())
for name in names[:len(names)//2]: print(*(["--skip"] if sys.argv[2]=="2" else []),"tests::"+name,sep="\n")' "$S/tree/$SW/🔁️replica/⚙️engine/🧪️tests/🦀️.rs" $1; }
case $STEP in
 tiers) cargo rust prototype $(packages tiers engine-ring)
  cargo rows release -p semio-framework-replica-tiers -- --ignored the_rows_of_the_week --nocapture
  grep -E "^differs|^rows " $LOGS/$STEP-rows.log | head -20
  run vectors repo stage test $S -- "$SW/🎣️tiers/🧪️tests/🟦️.ts" ;;
 refresh) cargo rust prototype $(packages engine-drift engine-refresh) ;;
 history) cargo rust prototype $(packages engine-history journal git) ;;
 engine-1) cargo rust prototype -p semio-framework-replica-engine --lib --test scenarios -- --exact $(half 1) ;;
 engine-2) cargo rust prototype -p semio-framework-replica-engine --test scenarios --test set-backlog --test unchanged-backlog -- --exact $(half 2) ;;
 compile) cargo rust prototype --no-run $(packages engine tiers engine-ring engine-drift engine-refresh engine-history daemon journal git) ;;
 typecheck) run types repo stage typecheck $S ;;
 *) exit 2 ;;
esac
echo "step $STEP ended with $code after $SECONDS s"; exit $code
