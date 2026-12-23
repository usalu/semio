#!/bin/zsh
# 🤫️ Gives the last large parts of one test run their memory: whenever a part has waited 90 s for growth, the replica daemon is restarted, which
# frees about 2 GB for a minute. At most once every 4 minutes. Ends with the run and prints its numbers; ends the run before a second pass.
# Usage: quiet-window.sh <manifest part, e.g. 🖼️bitmap/Cargo.toml>
setopt nonomatch; cd /Users/ueli/Documents/semio; export SEMIO_LANGUAGE=en LC_ALL=en_US.UTF-8; here=${0:A:h} last=0 pid=
find_pid(){ ps -axwwo pid=,command= | python3 -c '
import sys
for line in sys.stdin.buffer.read().decode("utf-8","replace").splitlines():
    pid,command=line.split(None,1)
    if command.split()[0].endswith("/repo") and " cargo --store" in command and sys.argv[1] in command and "prototype -- test " in command: print(pid); break' "$1"; }
until pid=$(find_pid "$1") && [ -n "$pid" ]; do sleep 10; done; echo "$(date +%T) watching $pid"
while kill -0 $pid 2>/dev/null; do
  runs=(.cache/f/runs/*-$pid-*(N)); [ $#runs -gt 1 ] && { kill -TERM $pid; echo "$(date +%T) second pass ended"; break; }
  waited=$(repo capacity status 2>/dev/null | awk '$2=="waiting"&&/cargo-growth/{for(i=1;i<=NF;i++)if($i=="since"){s=$(i+1);sub("s,","",s);if(s+0>m)m=s+0}}END{print m+0}')
  [ $waited -gt 90 ] && [ $(( $(date +%s) - last )) -gt 240 ] && { echo "$(date +%T) part waited ${waited}s, replica $(sh "$here/restart-replica.sh" ~/.cache/semio-backup-20261222/replica-caretaker 2>&1 | tail -1 | tail -c 160)"; last=$(date +%s); }
  sleep 70
done
log=$(ls -d .cache/f/runs/*-$pid-* | head -1)/output.log
echo "$(date +%T) units $(grep -acE '^ +Compiling' $log) $(grep -aE '^test result' $log | awk '{p+=$4;f+=$6;i+=$8} END{print "passed",p+0,"failed",f+0,"ignored",i+0}')"
grep -aE '^test .*FAILED$|^error(\[|: )' $log | sort -u | cut -c1-220 | head -30
