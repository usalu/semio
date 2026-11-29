#!/usr/bin/env bash
# Usage: cand08.sh <asset id> [r3-validate args]   PW-08 plants: build the candidate (no publish), then validate it (volume rules) as one capacity request each; output 🗑️generated/volume-findings/cand/<id>.{build,validate}.txt
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$HERE/../.."
P="$K/../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
id="$1"; shift; O="$K/🗑️generated/volume-findings/cand"; mkdir -p "$O"
(cd "$K/🧰️scripts/PW-08" && repo capacity run --memory=${MEMORY:-1500} -- timeout 900 "$BUN" build.ts "$id") > "$O/$id.build.txt" 2>&1
(cd "$P" && repo capacity run --memory=${MEMORY:-1800} -- timeout ${LIMIT:-2400} "$BUN" r3-validate.ts --file "$K/🗑️generated/PW-08/$id/🔣️.json" --no-print "$@") > "$O/$id.validate.txt" 2>&1
grep -v "^\[capacity\]" "$O/$id.validate.txt" | cut -c1-330
