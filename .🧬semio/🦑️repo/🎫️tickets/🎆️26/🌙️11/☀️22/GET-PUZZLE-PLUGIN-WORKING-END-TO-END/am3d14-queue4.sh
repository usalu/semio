#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
S="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
while pgrep -u "$(id -u)" -f "[a]m3d14-queue2.sh" >/dev/null; do sleep 20; done
"$T/am3d14-persist.sh" "$G/am3d14-97.log" 2500 --manifest-path "$S" --test editor-original-emission -- --nocapture
"$T/am3d14-queue3.sh"
