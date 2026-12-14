#!/bin/sh
# 🧾 Execution only: verify.sh, then render.sh (proof, SVG, PNG), of one plant under one capacity grant: run-proof.sh <bun> <slug> <category/slug> <tag> "<render row>"...
bun="$1"; slug="$2"; ref="$3"; tag="$4"; shift 4
D="$(dirname "$0")"
sh "$D/verify.sh" "$bun" "$slug" "$tag"
sh "$D/render.sh" "$bun" "$ref" "$@"
