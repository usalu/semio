#!/bin/sh
# ⏳️ Usage: settled.sh [minutes]; waits until every caller of the byte-reference change set names `StoredReference`, exit 1 when the time is over.
cd "$(dirname "$0")/../../../../../../../.." || exit 1
end=$(( $(date +%s) + ${1:-20} * 60 ))
while grep -qE 'Vec<(::)?protocol::ImageReference>' "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs" "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔁️mutations-expansion/🦀️.rs"; do
  [ "$(date +%s)" -lt "$end" ] || { echo "[settled] change set still incomplete" >&2; exit 1; }
  sleep 10
done
