#!/bin/sh
# 🧩️ Design B without the gateway window, from the frozen baseline clone design-b-base: sh design-b-guest.sh <target tree>
set -u
T=$(cd "$(dirname "$0")" && pwd)
C=/Users/ueli/Documents/semio/.cache/native-mcp
[ -d "$1" ] || { echo "no tree $1: refresh an existing one, never a new full clone"; exit 1; }
rsync -a --delete --exclude target "$C/design-b-base"/ "$1"/
for s in head-v2 chain-seed sparse-window window-guest load-window history-damage window-law window-position history-facts window-flag projection-retire window-history-refusal head-due-version chain-previous window-observations window-named window-read-refusal; do
  out=$(python3 "$T/$s/apply.py" --root "$1" 2>&1); rc=$?
  echo "== $s rc=$rc: $(echo "$out" | tail -1 | cut -c1-200)"
  [ $rc = 0 ] || { echo "$out" | tail -12; exit 1; }
done
python3 "$T/lock-edges/apply.py" --root "$1" | tail -1
TC=nightly-2026-07-20-aarch64-apple-darwin
export RUSTUP_TOOLCHAIN=$TC RUSTC=$(rustup which rustc --toolchain $TC) CARGO_NET_OFFLINE=true
cd /private/tmp
cargo metadata --offline --format-version 1 --manifest-path "$1/🌎️hub/Cargo.toml" >/dev/null 2>&1
for m in Cargo.toml 🧰️framework/Cargo.toml 🌎️hub/Cargo.toml; do
  echo "$m locked-refusals=$(cargo metadata --locked --offline --format-version 1 --manifest-path "$1/$m" 2>&1 >/dev/null | grep -c 'cannot update the lock')"
done
echo DONE
