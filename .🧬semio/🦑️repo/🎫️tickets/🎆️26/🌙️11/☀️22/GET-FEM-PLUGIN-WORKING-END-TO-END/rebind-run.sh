#!/usr/bin/env bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/rebind"
source "$D/refedit-env.sh"
mkdir -p "$G"; rm -f "$G/$1.done"
name="$1"; dir="$2"; shift 2
(cd "$dir" && cargo test "${CARGO_FLAGS[@]}" --no-fail-fast --message-format short "$@" > "$G/$name.log" 2>&1; echo "rc=$?" >> "$G/$name.log")
echo done > "$G/$name.done"
