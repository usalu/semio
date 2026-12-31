#!/bin/bash
# ⛓️ chain-a.sh: the progress sheets, then the proofs of hornbeam-hedge, hosta-clump and privet-hedge, one after the other; logs in 🗑️generated/p2/.
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/p2"
"$T/scripts/p2/five.sh" hornbeam-hedge autumn-colour > "$G/five-hornbeam.log" 2>&1
"$T/scripts/p2/five.sh" hosta-clump autumn-yellow shoots > "$G/five-hosta.log" 2>&1
"$T/scripts/p2/five.sh" privet-hedge leafing-out full-leaf leaf-thinning winter-thin > "$G/five-privet.log" 2>&1
for a in hornbeam-hedge hosta-clump privet-hedge; do "$T/proof.sh" ABC check "$a" > "$G/proof-$a.log" 2>&1; done
