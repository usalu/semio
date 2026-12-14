#!/bin/zsh
# ⛓️ The closing runs strictly one after the other, one grant of the memory queue at a time: chain.sh <pid> waits for the process <pid> (the running proof stream) to end, then asks for the proofs that are still open (every person of `people.txt` without nine clean checks on the digest of the moment), then the silhouette case and the model case through `adapter.ts`. Progress in `$GEN/log/chain.txt`.
source "${0:A:h}/env.sh"
say() { echo "$(date +%H:%M:%S) $*" >> "$GEN/log/chain.txt"; }
while kill -0 "$1" 2>/dev/null; do sleep 20; done
say "stream ended"
zsh "$D/q.sh" 1100 20000 reprove-3 "$D/reprove.sh" $(cat "$D/people.txt") > /dev/null 2>&1; say "proofs done"
zsh "$D/q.sh" 2500 7200 suite-silhouette-3 "$D/suites.sh" native catalog-silhouette > /dev/null 2>&1; say "silhouette case done"
zsh "$D/q.sh" 2500 14000 suite-model-3 "$D/suites.sh" native model-catalog > /dev/null 2>&1; say "model case done"
