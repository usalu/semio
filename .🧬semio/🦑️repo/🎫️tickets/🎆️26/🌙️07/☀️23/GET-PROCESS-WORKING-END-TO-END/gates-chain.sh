#!/bin/zsh
# 🔁️ Reruns the given gates, waiting for >=8 GiB free on the rust cache before each and retrying a gate that ends on ENOSPC (infra).
T=${0:A:h}; G=$T/🗑️generated; R=${T:h:h:h:h:h:h:h}
free() { df -k "$R/.cache" | awk 'NR==2{print int($4/1048576)}'; }
for n in "$@"; do
  for attempt in 1 2 3; do
    until (( $(free) >= 8 )); do sleep 30; done
    "$T/rust-gates-run.sh" $n
    grep -q "No space left on device" $G/rust-gates-$n.txt || break
  done
done
