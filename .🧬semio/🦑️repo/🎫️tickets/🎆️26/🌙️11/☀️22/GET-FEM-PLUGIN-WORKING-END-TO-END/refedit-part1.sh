#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/refedit"
source "$D/refedit-env.sh"
rm -f "$G/p1.done"
(cd /c/semio && cargo test "${CARGO_FLAGS[@]}" -p semio-os-store-one-item-publication --test commit-policy --no-fail-fast --message-format short > "$G/f1.log" 2>&1; echo "rc=$?" >> "$G/f1.log")
(cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d" && cargo test "${CARGO_FLAGS[@]}" -p semio-s-artifact-fem-3d-editor --test editor_app --test editor_app_2 --no-fail-fast --message-format short > "$G/s3d.log" 2>&1; echo "rc=$?" >> "$G/s3d.log")
(cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" && cargo test "${CARGO_FLAGS[@]}" -p semio-s-artifact-fem-2d-editor --test editor_app --test editor_app_2 --no-fail-fast --message-format short > "$G/s2d.log" 2>&1; echo "rc=$?" >> "$G/s2d.log")
echo done > "$G/p1.done"
