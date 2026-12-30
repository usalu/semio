#!/bin/sh
# usage: listing-m22.sh; after copy-chain.sh the full listing of m22, started again at most ten times when the machine was silent; then the other machines may go on.
T="${0%/*}"; while pgrep -f copy-chain.sh >/dev/null; do sleep 10; done
n=0; until python3 -B -I "$T/full-listing.py" m22 2; do n=$((n+1)); [ $n -ge 10 ] && break; sleep 240; done; rm -f "$T/🗑️generated/others-wait"
