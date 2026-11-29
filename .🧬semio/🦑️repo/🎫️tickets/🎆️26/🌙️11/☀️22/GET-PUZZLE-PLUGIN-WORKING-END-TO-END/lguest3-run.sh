#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"
C='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/📦️packages/🦀️rust'
timeout 3000 bash "$T/lclose-native-tests.sh" "$C" --lib --no-run > "$T/🗑️generated/lguest3-build4.log" 2>&1
echo "exit=$?" >> "$T/🗑️generated/lguest3-build4.log"
timeout 3000 bash "$T/lguest3-check.sh" "$C" --lib > "$T/🗑️generated/lguest3-check.log" 2>&1
echo "exit=$?" >> "$T/🗑️generated/lguest3-check.log"
