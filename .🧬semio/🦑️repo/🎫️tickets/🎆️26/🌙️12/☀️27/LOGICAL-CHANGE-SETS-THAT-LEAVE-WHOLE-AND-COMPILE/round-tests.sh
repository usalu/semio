#!/bin/zsh
# usage: round-tests.sh <log folder> <round> <new|rest|one <program> <test…>>; through hub-slot.py. Runs the test programs short-round.sh left in <log folder>/bins-<round>, in the sandbox of next-binary-run.sh (nothing is published, sealed or installed): `new` the new cases by name, `rest` every program whole, the long scenarios last. `one` the named tests of one program alone, one thread, one after the other. SKIP="<program> …" leaves programs of `rest` out. Four test threads otherwise. A program that hangs ends after its share of 25 minutes. One line per test that failed.
LOGS=$1 ROUND=$2 WHAT=$3 T=${0:A:h} BINS=$1/bins-$2; code=0; SECONDS=0; typeset -A D F
while IFS=$'\t' read -r directory name file; do D[$name]=$directory; F[$name]=$file; done < $BINS/list.tsv
echo "programs: ${(k)F}"
run() { local tag=$1 name=$2; shift 2; (( SECONDS < ${CAP_TESTS:-1500} )) || { echo "NOT RUN, no time left: $tag"; code=3; return; }
 CAP_SECONDS=$(( ${CAP_TESTS:-1500} - SECONDS )) zsh $T/next-binary-run.sh $LOGS/tests-$ROUND-$tag.log zsh -c 'cd "$1" && shift && exec "$@"' test $D[$name] $F[$name] --test-threads=${THREADS:-4} "$@" > $LOGS/tests-$ROUND-$tag.sum; local r=$?; (( r )) && code=$r
 echo "$tag exit $r after $SECONDS s: $(grep -h '^test result' $LOGS/tests-$ROUND-$tag.log | tail -1)"; grep -hE '^test .*FAILED$' $LOGS/tests-$ROUND-$tag.log; grep -h '^stopped' $LOGS/tests-$ROUND-$tag.sum; }
if [[ $WHAT == new ]]; then
 run new scenarios a_register_far_behind old_unsent_work_stays held_files_cost_no_journal an_earlier_content_the_kept_chain a_released_path_is_judged a_file_older_than_the_head a_listed_file_the_replica_merged a_file_waits_for_the_named_file a_changed_importer_of_a_new_file the_names_of_a_script a_file_that_equals_the_head an_order_from_outside an_ordered_rebaseline_sets_back a_parked_set_waits a_history_that_takes_longer the_kept_index_warns an_edit_without_a_base_over a_put_that_came a_backlog_leaves_over a_stored_copy_is_not_published after_a_silence_clean_edits
elif [[ $WHAT == one ]]; then
 P=$4; shift 4; THREADS=1 ; for n in "$@"; do run one-$P-${n##*::} $P --exact $n; done
else
 for name in ${(k)F}; do [[ $name == scenarios || $name == throughput || " $SKIP " == *" $name "* ]] || run $name $name; done
 for name in scenarios throughput; do [[ " $SKIP " == *" $name "* ]] || run $name $name; done
fi
echo "tests ended with $code after $SECONDS s"; exit $code
