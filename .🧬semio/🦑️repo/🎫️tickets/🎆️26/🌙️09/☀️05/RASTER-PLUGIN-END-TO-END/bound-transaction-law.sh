#!/usr/bin/env bash
# Store law "bound document records a transaction gesture", natively from l2n. One job; stops itself below 14.2 GiB free.
REPO=/Users/ueli/.local/bin/repo
SELF=${BASH_SOURCE[0]}; G=$(cd "$(dirname "$SELF")" && pwd)/🗑️generated; LOG="$G/bound-transaction-law.txt"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off CARGO_NET_OFFLINE=true RUST_MIN_STACK=67108864
cd /private/tmp/l2n || exit 2
set -m
if [ -z "${LAW_GRANTED:-}" ]; then
  trap 'kill -TERM -- -$child 2>/dev/null; exit 143' TERM INT HUP
  rm -f "$LOG"
  for _ in $(seq 1 90); do
    LAW_GRANTED=1 "$REPO" capacity run --memory=1280 --cpu=1 -- bash "$SELF" & child=$!
    wait $child; rc=$?
    [ -e "$LOG" ] && exit $rc
    sleep 60
  done
  echo "no capacity in the retry window"; exit 75
fi
LIVE=/Users/ueli/Documents/semio; L3=/private/tmp/l2n; links=()
unlink_modules() { local l; for l in "${links[@]}"; do [ -L "$l" ] && rm "$l"; done; links=(); }
link_one() { [ -e "$2" ] || [ -L "$2" ] || { ln -s "$1" "$2" && links+=("$2"); }; }
link_modules() {
  local e n i
  mkdir -p "$L3/node_modules"
  for e in "$LIVE"/node_modules/* "$LIVE"/node_modules/.bin; do
    n=${e##*/}
    if [[ $n == @* && -d "$L3/node_modules/$n" && ! -L "$L3/node_modules/$n" ]]; then
      for i in "$e"/*; do link_one "$i" "$L3/node_modules/$n/${i##*/}"; done
    else link_one "$e" "$L3/node_modules/$n"; fi
  done
}
trap unlink_modules EXIT
link_modules
cp Cargo.lock "$G/l2n-Cargo.lock.before"
"$REPO" cargo --store=shared --configuration=prototype --parallelism=1 -- test --no-fail-fast --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/Cargo.toml" -p semio-os-store-durable-group-tests --lib -- bound_transaction_tests published_reload > "$LOG" 2>&1 & build=$!
trap 'kill -TERM -- -$build 2>/dev/null; cp "$G/l2n-Cargo.lock.before" Cargo.lock; exit 143' TERM INT HUP
while kill -0 $build 2>/dev/null; do
  free=$(df -k /private/tmp | awk 'NR==2{print $4}')
  if [ "$free" -lt 14890000 ]; then echo "stopped: disk below 14.2 GiB" >> "$LOG"; kill -TERM -- -$build; break; fi
  sleep 10
done
wait $build; rc=$?
cp "$G/l2n-Cargo.lock.before" Cargo.lock
echo "rc=$rc"; grep -aE '^(error|test |test result)|FAILED|panicked|^stopped' "$LOG" | cut -c1-260 | head -30
exit $rc
