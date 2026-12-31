#!/bin/zsh
# ⛓️ small-chain.sh: the small type checks of the critical path one after the other, on the small copy beside the lane: a-whole-graph (34 files), then the gate stages with path-modules (joint 42, 68 files). Starts when the sandbox check has ended.
T=${0:A:h}; G=$T/🗑️generated; export TYPES7_MEMORY=3072 TYPES7_HEAP=2300
while pgrep -f 'types-small.sh sandbox-behind-and-sidecar' >/dev/null; do sleep 3; done
TYPES7_ONLY=$G/judge-a-whole-graph-is-read-on-request.txt /bin/zsh $T/types-small.sh a-whole-graph-is-read-on-request-stage > $G/types-small-graph.out 2>&1; echo "EXIT $?" >> $G/types-small-graph.out
TYPES7_ONLY=$T/first-joint-types-42.txt /bin/zsh $T/types-small.sh joint-types-42-CHECK-ONLY-stage
