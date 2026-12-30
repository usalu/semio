#!/bin/zsh
# Runs one lane test group: run-group.sh <name> <cargo test args...>
T=${0:A:h}
n=$1; shift
before=$(grep -c "^$n EXIT" "$T/🗑️generated/stage-lane.txt")
(MIN_DISK_GIB=${MIN_DISK_GIB:-11} CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 LAY=1 zsh "$T/stage-cargo.sh" $n lowpoly test --no-fail-fast "$@" > /dev/null 2>&1 &)
sleep 2
until [ "$(grep -c "^$n EXIT" "$T/🗑️generated/stage-lane.txt")" -gt "$before" ]; do sleep 10; done
grep "^$n" "$T/🗑️generated/stage-lane.txt" | tail -2
L="$T/🗑️generated/$n.log"
grep -E "^error" "$L" | sort | uniq -c | head -8
grep -E "^test result" "$L" | awk '{p+=$4;f+=$6;i+=$8} END{print NR" suites passed="p" failed="f" ignored="i}'
grep -E "^test .* FAILED" "$L" | cut -c1-220 | head -40
