#!/bin/sh
# 🔬 Runs each law of one test binary in its own process with a timeout; usage: run-mesh-laws.sh BINARY OUTDIR [TIMEOUT]
B="$1"; O="$2"; TO="${3:-180}"; mkdir -p "$O"
for n in $("$B" --list 2>/dev/null | sed -n 's/: test$//p'); do
  f="$O/${n##*::}.log"
  RUST_MIN_STACK=134217728 perl -e 'alarm shift; exec @ARGV' "$TO" "$B" --exact "$n" --nocapture --test-threads=1 > "$f" 2>&1
  echo "$? $n"
done
