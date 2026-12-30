#!/bin/zsh
# usage: seal-step.sh <compile|tests|trial> <log folder>; one hub slot of 45 minutes on next-binary-seal-stage. Every build and test runs through next-binary-run.sh (sandbox no-publish.sb, SEMIO_REPO_SELF_REINSTALL=off); nothing is published, sealed, approved or installed.
STEP=$1 LOGS=$2; T=${0:A:h}; export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off; SECONDS=0; code=0
S=$HOME/.local/share/semio/next-binary-rounds-stage; OUT=$HOME/.local/share/semio/candidate-2; mkdir -p $LOGS
P=(); for p in engine tiers engine-ring engine-drift engine-refresh engine-history engine-follow daemon journal git supervisor native apply; do P+=(-p semio-framework-replica-$p); done; P+=(-p semio-framework-attest)
run() { local log=$LOGS/$STEP-$1.log; shift; (( SECONDS < ${CAP_TOTAL:-2640} )) || { echo "not run, no time left: $log"; code=3; return 3; }; CAP_SECONDS=$(( ${CAP_TOTAL:-2640} - SECONDS )) zsh $T/next-binary-run.sh $log "$@"; local rc=$?; (( rc )) && code=$rc; return $rc; }
cargo() { local name=$1 configuration=$2; shift 2; run $name repo stage cargo $S --store=shared --configuration=$configuration -- "$@"; }
state() { { ls -laT /Users/Shared/semio-store/v1/native/*/ "$HOME/Library/Application Support/semio/fleet/entry/native" "$HOME/.local/share/semio/repo/g"; ls /Users/Shared/semio-store/v1/native/*/*/; } 2>/dev/null | grep -v -e '\.lock' -e ' \.\.$' > $1; }
state $LOGS/$STEP-state-before.txt
case $STEP in
 compile)
  rm -f $LOGS/compile.go
  until cargo build prototype test --locked --no-run $P; do
   echo "compile failed after $SECONDS s; waiting for $LOGS/compile.go"
   until [[ -e $LOGS/compile.go ]]; do (( SECONDS < ${CAP_TOTAL:-2640} - 540 )) || { echo "no time for another compile"; break 2; }; sleep 5; done
   rm -f $LOGS/compile.go; code=0
  done ;;
 check)
  export QUICK=1
  cargo check prototype check --locked --tests --keep-going $P -p semio-framework-repo-cli ;;
 tests)
  rm -f $LOGS/tests.go
  until cargo build prototype test --locked --no-run --message-format=json-render-diagnostics $P; do
   echo "compile failed after $SECONDS s; waiting for $LOGS/tests.go"
   until [[ -e $LOGS/tests.go ]]; do (( SECONDS < ${CAP_TOTAL:-2640} - 540 )) || { echo "no time for another compile"; break 2; }; sleep 5; done
   rm -f $LOGS/tests.go; code=0
  done
  grep -q "could not compile" $LOGS/tests-build.log || {
  python3 -I -c 'import json,os,sys
for line in open(sys.argv[1],encoding="utf8",errors="replace"):
    if "\"compiler-artifact\"" not in line: continue
    try: row=json.loads(line[line.index("{"):])
    except ValueError: continue
    if row.get("executable") and row["profile"]["test"]: print(os.path.dirname(row["manifest_path"]), row["target"]["name"], row["executable"], sep="\t")' $LOGS/tests-build.log > $LOGS/tests-binaries.txt
  binary() { local name=$1 directory=$2 file=$3; shift 3; run $name zsh -c 'cd "$1" && shift && exec "$@"' binary $directory $file "$@"; }
  bins=/private/tmp/claude-501/s/674122053150/scratchpad/bins-final; rm -rf $bins; mkdir -p $bins; index=0
  while IFS=$'\t' read -r directory name file; do
   cp $file $bins/$((index))-$name; printf '%s\t%s\t%s\n' $directory $name $bins/$((index++))-$name
  done < $LOGS/tests-binaries.txt > $bins/list.tsv
  while IFS=$'\t' read -r directory name file; do
   case $name in
    scenarios) scenarios=($directory $file) ;;
    semio_framework_replica_supervisor) supervisor=($directory $file) ;;
    semio_framework_replica_daemon) daemon=($directory $file) ;;
   esac
  done < $bins/list.tsv
  binary new-01 $scenarios a_register_far_behind
  binary new-02 $scenarios old_unsent_work_stays
  binary new-03 $scenarios held_files_cost_no_journal
  binary new-04 $scenarios an_earlier_content_the_kept_chain
  binary new-05 $scenarios a_released_path_is_judged a_file_older_than_the_head a_listed_file_the_replica_merged
  binary new-06 $scenarios a_file_waits_for_the_named_file a_changed_importer_of_a_new_file the_names_of_a_script
  binary new-07 $scenarios a_file_that_equals_the_head an_order_from_outside an_ordered_rebaseline_sets_back a_parked_set_waits a_history_that_takes_longer the_kept_index_warns
  binary new-08 $supervisor code::tests
  binary new-09 $daemon every_turn_gap turn_gap an_unsealed_daemon a_daemon_whose_store_never_answers
  binary new-10 $scenarios an_edit_without_a_base_over a_put_that_came a_backlog_leaves_over a_stored_copy_is_not_published after_a_silence_clean_edits
  if (( code == 0 )); then
   S=$HOME/.local/share/semio/next-binary-counter-stage
   if cargo counter prototype test --locked --no-run --message-format=json-render-diagnostics -p semio-framework-replica-engine; then
    file=$(python3 -I -c 'import json,sys
for line in open(sys.argv[1],encoding="utf8",errors="replace"):
    if "\"compiler-artifact\"" in line:
        row=json.loads(line[line.index("{"):])
        if row.get("executable") and row["target"]["name"]=="scenarios": print(row["executable"],os.path.dirname(row["manifest_path"]) if False else row["manifest_path"].rsplit("/",1)[0],sep="\t")' $LOGS/$STEP-counter.log | tail -1)
    for name in a_register_far_behind_the_fleet_head_with_a_changed an_earlier_content_the_kept_chain held_files_cost_no_journal a_file_waits_for_the_named a_file_older_than_the_head a_listed_file_the_replica_merged; do
     binary counter-$name ${file#*$'\t'} ${file%%$'\t'*} $name
    done
    code=0; echo "counter-proofs: each of the six above must have FAILED"
   fi
  else echo "no counter-proofs: the new tests are not green"; fi
  } ;;
 trial)
  mkdir -p $OUT
  if cargo build release build --locked -p semio-framework-repo-cli --bin repo --message-format=json-render-diagnostics; then
   file=$(python3 -I -c 'import json,sys
found=""
for line in open(sys.argv[1],encoding="utf8",errors="replace"):
    if "\"compiler-artifact\"" not in line: continue
    try: row=json.loads(line[line.index("{"):])
    except ValueError: continue
    if (row.get("executable") or "").endswith("/repo"): found=row["executable"]
print(found)' $LOGS/trial-build.log)
   if [[ -f $file ]]; then
    cp $file $OUT/repo && shasum -a 256 $OUT/repo
    (cd /Users/ueli/Documents/semio && repo capacity run --memory=1024 -- zsh $T/base-trial.sh $OUT/repo /private/tmp/claude-501/s/674122053150/scratchpad/base-trial-$$ --expect=repaired) > $LOGS/trial-cases.log 2>&1 || code=1
    grep -E "as expected|DIFFERS|^case|NOT PROVEN|NOT REFUSED|trial stopped|daemons ended" $LOGS/trial-cases.log | cut -c1-260
   else echo "no program named in $LOGS/trial-build.log"; code=1; fi
  fi ;;
 *) exit 2 ;;
esac
state $LOGS/$STEP-state-after.txt
if cmp -s $LOGS/$STEP-state-before.txt $LOGS/$STEP-state-after.txt; then echo "store, entry and installed versions unchanged"; else echo "CHANGED: store, entry or installed versions"; diff $LOGS/$STEP-state-before.txt $LOGS/$STEP-state-after.txt | head -20; fi
echo "step $STEP ended with $code after $SECONDS s"; exit $code
