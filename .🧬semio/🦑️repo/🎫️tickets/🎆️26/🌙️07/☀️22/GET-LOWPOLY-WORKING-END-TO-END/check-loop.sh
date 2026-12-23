#!/bin/zsh
# 🔁️ One shared full check for all lowpoly workers: after sources changed and then rested for REST seconds, checks the whole artifact workspace with all test targets and publishes 🗑️generated/check-latest.txt (time, exit code, every error with file and line) and check-latest.log. Usage: check-loop.sh   Env: REST=45. Stop: create 🗑️generated/check-loop.stop
set -u
here=${0:A:h}; root=${here%%/.🧬semio/*}; out="$here/🗑️generated"; rest=${REST:-45}; n=0
watch=("$root/✏️s/🔌️plugins/💠️lowpoly" "$root/🧰️framework/🔨️modules/🧊️3d" "$root/🧰️framework/🔨️modules/🔲️pixels" "$root/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin" "$root/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store")
newest() { find $watch \( -name '*.rs' -o -name Cargo.toml \) -newer "$1" -print -quit 2>/dev/null; }
seen="$out/check-loop.seen"; [ -f "$seen" ] || touch -t 202001010000 "$seen"
while [ ! -f "$out/check-loop.stop" ]; do
  if [ -z "$(newest "$seen")" ]; then sleep 10; continue; fi
  touch "$out/check-loop.now"; sleep $rest
  if [ -n "$(newest "$out/check-loop.now")" ] && [ $n -lt 8 ]; then n=$((n + 1)); continue; fi
  n=0; touch "$seen.next"
  zsh "$here/lowpoly-native.sh" check-full artifact check --keep-going --tests --workspace; code=$?
  mv "$seen.next" "$seen"; cp "$out/check-full.log" "$out/check-latest.log"
  { echo "finished $(date +%T) exit $code"; grep 'could not compile' "$out/check-latest.log" | sort -u; echo; grep -A12 -E '^error' "$out/check-latest.log" | grep -v 'could not compile' | cut -c1-320; } > "$out/check-latest.txt"
done
rm -f "$out/check-loop.stop"
