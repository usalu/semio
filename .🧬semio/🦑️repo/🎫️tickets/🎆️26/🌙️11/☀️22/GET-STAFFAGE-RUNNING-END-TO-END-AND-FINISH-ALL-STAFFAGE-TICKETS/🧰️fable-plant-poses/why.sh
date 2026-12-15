#!/bin/sh
# 🔦 why.ts on the candidates under one small grant: why.sh <bun> <slug>:<scale>:<pose>:<view>...
bun="$1"; shift
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; mkdir -p "$G/why"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 repo capacity run --memory=500 --language=en -- "$0" "$bun" "$@" 2> "$G/why/gate-$$.txt"; exit 0; fi
for row in "$@"; do slug="${row%%:*}"; rest="${row#*:}"; scale="${rest%%:*}"; rest="${rest#*:}"; "$bun" "$D/why.ts" "$D/landing/$slug.json" "$scale" "${rest%%:*}" "${rest#*:}" > "$G/why/$(echo "$row" | tr ':' '-').txt" 2>&1; done
