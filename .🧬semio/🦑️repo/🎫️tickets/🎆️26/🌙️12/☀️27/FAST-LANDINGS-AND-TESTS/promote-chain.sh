#!/bin/zsh
# 🔗️ promote-chain.sh <stages of one call, joined by +>...: one would-promote call after the other through promote-after.sh; PROMOTE_NICE and BOUNDED_NICE pass on. Ordinary priority only for calls the coordinating session names.
for c in "$@"; do echo "== $c $(date +%T)"; python3 -I ${0:A:h}/hub-calm.py wait 600 || { echo "NOT STARTED: the hub is too busy"; exit 6; }; /bin/zsh ${0:A:h}/promote-after.sh - ${(s:+:)c}; done
