#!/bin/bash
# ⛓️ chain.sh <letters> <check|no-check> <asset…>: the proofs of several plants one after the other (one slot at a time), each log in 🗑️generated/q2a/<asset>.run.txt.
T="$(cd "$(dirname "$0")/../.." && pwd)"; letters="$1"; mode="$2"; shift 2
for a in "$@"; do "$T/proof.sh" "$letters" "$mode" "$a" > "$T/🗑️generated/q2a/$a.run.txt" 2>&1; done
