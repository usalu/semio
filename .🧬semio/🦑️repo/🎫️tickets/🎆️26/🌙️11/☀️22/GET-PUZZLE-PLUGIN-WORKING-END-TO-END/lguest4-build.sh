#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; tag="${1:-b1}"
C='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/📦️packages/🦀️rust'
cd /home/deck/semio
timeout 3000 bash "$T/lclose-native-tests.sh" "$C" --lib --no-run > "$G/lguest4-$tag.log" 2>&1
rc=$?
echo "exit=$rc" >> "$G/lguest4-$tag.log"
if [ $rc = 0 ]; then B=$(grep -h "Executable unittests" "$G/lguest4-$tag.log" | sed 's/.*(\(.*\))$/\1/'); cp "$B" "$G/lguest4-bin-$tag"; fi
