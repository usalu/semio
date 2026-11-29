#!/usr/bin/env bash
# Usage: validate-file.sh <label> <asset json> [r3-validate args]   one capacity request; output 🗑️generated/volume-findings/cand/<label>.validate.txt (no print checks, volume rules as asked)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$HERE/../.."
P="$K/../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
label="$1"; file="$2"; shift 2; O="$K/🗑️generated/volume-findings/cand"; mkdir -p "$O"
(cd "$P" && repo capacity run --memory=${MEMORY:-1800} -- timeout ${LIMIT:-2400} "$BUN" r3-validate.ts --file "$file" --no-print "$@") > "$O/$label.validate.txt" 2>&1
grep -v "^\[capacity\]" "$O/$label.validate.txt" | cut -c1-330
