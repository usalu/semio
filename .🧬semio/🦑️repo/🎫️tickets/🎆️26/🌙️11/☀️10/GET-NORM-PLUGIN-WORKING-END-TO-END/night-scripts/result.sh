# usage: result.sh <norm> <mode> <n>: counts and failures of one run
cd /Users/ueli/Documents/semio; T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM*)"; o=/private/tmp/claude-501/s/630522798485/scratchpad/last-$1.txt
tr '\r' '\n' < "$T/🗑️generated/$1-$2-$3.txt" | sed 's/\x1b\[[0-9;]*m//g' > "$o"
date; tail -2 /private/tmp/claude-501/-Users-ueli-Documents-semio/5aec7f45-c385-4b6c-861f-e33dd1ca4b9f/tasks/bnw523yhp.output
grep -aE '^test result' "$o" | awk '{p+=$4;f+=$6;i+=$8} END {print "suites",NR,"passed",p+0,"failed",f+0,"ignored",i+0}'
grep -aE '^error' "$o" | sort | uniq -c | sort -rn | cut -c1-210 | head -14
grep -aE '^test .*FAILED' "$o" | cut -c1-200 | sort -u | head -40
grep -aE 'SIGABRT|SIGSEGV|stack overflow|signal: ' "$o" | cut -c1-200 | sort -u | head -5
grep -aE "panicked at" "$o" | sed -E 's/thread .[^ ]* \([0-9]+\) //' | sed -E 's#.*(panicked at)#\1#' | cut -c1-190 | sort | uniq -c | sort -rn | head -14
