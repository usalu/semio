#!/bin/zsh
# usage: proofs.sh  one capacity grant (the caller's): whole and split verdicts of washbasin (real, broken) and beach-volleyball-player (split)
D="${0:A:h}"; G="${D:h}/🗑️generated/sonnet-model-catalog"
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript || exit 1
for spec in "used-washbasin-vanity whole" "used-washbasin-vanity 15" "used-washbasin-vanity whole broken" "used-washbasin-vanity 15 broken" "beach-volleyball-player 500"; do
  set -- ${=spec}; name="$1-$2${3:+-$3}"
  s=$(date +%s); "$B" "$D/split-proof.ts" $1 $2 "$G/proof-$name.json" $3 2> "$G/proof-$name.err" >> "$G/proofs.summary"; echo "$name exit $? secs $(( $(date +%s)-s ))" >> "$G/proofs.index"
done
