#!/bin/zsh
# usage: next-binary-test.sh <stage name under ~/.local/share/semio> <log file>; one hub slot: compile the Rust tests of the replica packages (on an error wait for the file <log>.go, then compile again, until minute 30), run them, then the TypeScript shared vectors (<log>.ts) and the type check (<log>.tsc).
STAGE=$1 LOG=$2; T=${0:A:h}; SW="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"; code=0; SECONDS=0
P=(); for p in engine tiers engine-ring engine-drift engine-refresh engine-history daemon journal git; do P+=(-p semio-framework-replica-$p); done
cargo() { zsh $T/next-binary-run.sh $LOG repo stage cargo $HOME/.local/share/semio/$STAGE --store=shared --configuration=prototype -- test --locked "$@"; }
rm -f $LOG.go
while ! cargo --no-run $P; do
 echo "compile failed after $SECONDS s; waiting for $LOG.go"
 while [[ ! -e $LOG.go ]]; do (( SECONDS < 1800 )) || exit 101; sleep 5; done; rm -f $LOG.go
done
echo "compiled after $SECONDS s"
cargo --no-fail-fast $P || code=$?
zsh $T/next-binary-run.sh $LOG.rows repo stage cargo $HOME/.local/share/semio/$STAGE --store=shared --configuration=release -- test --locked -p semio-framework-replica-tiers -- --ignored the_rows_of_the_week --nocapture || code=$?
grep -E "^differs|^rows " $LOG.rows | head -30
zsh $T/next-binary-run.sh $LOG.ts repo stage test $HOME/.local/share/semio/$STAGE -- "$SW/🎣️tiers/🧪️tests/🟦️.ts" || code=$?
grep -E "^ *[0-9]+ (pass|fail)$|✗|\(fail\)" $LOG.ts | tail -20
zsh $T/next-binary-run.sh $LOG.tsc repo stage typecheck $HOME/.local/share/semio/$STAGE || code=$?
grep -E "error TS" $LOG.tsc | head -20
exit $code
