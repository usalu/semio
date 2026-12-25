#!/bin/zsh
# 🤫️ Accompanies one test run: ends it before a second pass once its results are there, and prints its numbers.
# Usage: quiet-window.sh <manifest part, e.g. 🖼️bitmap/Cargo.toml>
setopt nonomatch; cd /Users/ueli/Documents/semio; export SEMIO_LANGUAGE=en LC_ALL=en_US.UTF-8; pid=
find_pid(){ ps -axwwo pid=,command= | python3 -c '
import sys
for line in sys.stdin.buffer.read().decode("utf-8","replace").splitlines():
    pid,command=line.split(None,1)
    if command.split()[0].endswith("/repo") and " cargo --store" in command and sys.argv[1] in command and "prototype -- test " in command: print(pid); break' "$1"; }
until pid=$(find_pid "$1") && [ -n "$pid" ]; do sleep 10; done; echo "$(date +%T) watching $pid"
while kill -0 $pid 2>/dev/null; do
  runs=(.cache/f/runs/*-$pid-*(N)); [ $#runs -gt 1 ] && grep -aqE '^test result' $runs[1]/output.log && { kill -TERM $pid; echo "$(date +%T) second pass ended"; break; }
  sleep 70
done
log=$(ls -d .cache/f/runs/*-$pid-* | head -1)/output.log
echo "$(date +%T) units $(grep -acE '^ +Compiling' $log) $(grep -aE '^test result' $log | awk '{p+=$4;f+=$6;i+=$8} END{print "passed",p+0,"failed",f+0,"ignored",i+0}')"
grep -aE '^test .*FAILED$|^error(\[|: )' $log | sort -u | cut -c1-220 | head -30
