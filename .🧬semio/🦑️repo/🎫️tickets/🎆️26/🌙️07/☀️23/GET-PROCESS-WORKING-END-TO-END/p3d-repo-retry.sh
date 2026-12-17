#!/bin/zsh
# 🔁️ Runs p3d-repo-gate.sh with the given cargo test args; on ENOSPC waits until the rust image shows 8 GiB free and retries up to 6 times. Log: 🗑️generated/p3d-repo.txt; final line `p3d-retry done status=N attempts=K` in rust-gates-status.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated
free_gib(){ df -g "$R/.cache/b/r/m" | awk 'NR==2{print $4}'; }
for attempt in 1 2 3 4 5 6; do
  until [ "$(free_gib)" -ge 8 ]; do sleep 20; done
  "$T/p3d-repo-gate.sh" "$@"
  grep -aq "No space left on device" $G/p3d-repo.txt || break
done
echo "p3d-retry done status=$(grep -a 'p3d-repo status' $G/rust-gates-status.txt | tail -1 | sed 's/.*status=\([0-9]*\).*/\1/') attempts=$attempt $(date +%T)" >> $G/rust-gates-status.txt
