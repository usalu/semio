#!/bin/zsh
# usage (cwd = checkout): local.sh <stage dir> <extra live dir relative to checkout> -- <test dir relative to the overlay build root>... : proof overlay of one stage, one bun process per test file, coordinator fallback (workers without headroom)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION";P=$T/🧰️scripts/H328/proof
stage=$1;extra=$2;shift;shift;shift
python3 $T/🧰️scripts/H300/make-proof.py $P $stage "+$extra" || exit 1
for t in "$@"; do
  f=$P/x/$t
  case "$f" in *.ts) ;; *) f="$f/🟦️.ts";; esac
  d=$(dirname "$f");cp "$f" "$d/h328.test.ts";echo "== $t";(cd "$d" && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun test ./h328.test.ts 2>&1 | grep -E "^\(fail\)|pass|fail|error" | head -12 | cut -c1-260)
done
rm -rf $P
