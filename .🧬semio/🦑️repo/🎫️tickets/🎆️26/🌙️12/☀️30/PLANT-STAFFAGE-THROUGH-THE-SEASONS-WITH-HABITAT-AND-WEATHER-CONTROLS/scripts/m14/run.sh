#!/bin/bash
# 🏃️ m14: build a plant to scratch, check or preview it. Usage: run.sh <asset> build|static|check|sheet [args…]. Engine runs go through `repo tools exec --light` inside a slot: direct runs were terminated from outside under load.
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/m14"; S=/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage; a="$1"; what="$2"; shift 2
engine() { lane="$1"; file="$2"; shift 2; cd /Users/ueli/Documents/semio && "$T/slot.sh" "$lane" repo tools exec --light bun -- "$S/🔨️modules/🍂️season/$file/🟦️.ts" --asset "$a" --season "$G/$a.json" "$@" 2>&1 | grep -v -E '^Run .* ended with exit code 0'; }
case "$what" in
  build) cd "$T/scripts/m14" && node "$a.ts" --out "$G/$a.json";;
  static) engine quick 🩺️check --static "$@";;
  check) engine proof 🩺️check "$@";;
  sheet) engine render 🖨️preview --out "$G/$a" "$@" | sed 's|.*/||';;
esac
