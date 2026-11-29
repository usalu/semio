#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
C='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/📦️packages/🦀️rust'
cd /home/deck/semio
timeout 3000 bash "$T/lguest3-check.sh" "$C" --lib > "$G/lguest4-check.log" 2>&1
echo "exit=$?" >> "$G/lguest4-check.log"
