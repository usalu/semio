#!/bin/sh
cd "$(dirname "$0")" || exit 1
for f in shared_args notices apps proofs args translations; do echo "### $f"; python3 -B $f.py; done
