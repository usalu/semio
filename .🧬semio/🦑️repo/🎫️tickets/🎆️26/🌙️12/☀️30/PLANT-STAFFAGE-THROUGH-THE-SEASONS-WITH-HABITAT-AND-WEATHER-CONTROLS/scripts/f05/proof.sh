#!/bin/bash
# 🎟️ proof.sh <letters> <check|no-check> <asset>: T/proof.sh, waited for with a fresh phase. The slots of T/proof.sh go to whoever polls first after one is freed, and every waiter polls every 2 s, so a waiter whose phase lies behind another's can wait for an hour; this one starts over after 40 to 80 s as long as it holds no slot. It never takes a slot outside T/proof.sh and never more than one.
T="$(cd "$(dirname "$0")/../.." && pwd)"; slots=/private/tmp/claude-501/s/257783524748/scratchpad/proof-slots; out="$(mktemp)"
while :; do
  "$T/proof.sh" "$1" "$2" "$3" > "$out" 2>&1 & pid=$!
  limit=$((40 + RANDOM % 40)); waited=0
  while kill -0 "$pid" 2>/dev/null; do
    sleep 1; waited=$((waited + 1))
    if [ "$waited" -ge "$limit" ] && ! grep -qx "$pid" "$slots"/*/pid 2>/dev/null; then kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; pid=""; break; fi
  done
  [ -n "$pid" ] && { wait "$pid"; cat "$out"; rm -f "$out"; exit 0; }
  sleep "0.$((RANDOM % 10))$((RANDOM % 10))"
done
