#!/bin/zsh
# 🏃️ Runs one TypeScript tool (of this folder, of the finish folder with `F:<tool>`, or an absolute path) with the pinned bun from the TypeScript package of staffage: run.sh <tool.ts> <args…>
source "${0:A:h}/env.sh"
t="$1"; [[ "$t" == F:* ]] && t="$F/${t#F:}"; [[ "$t" == /* ]] || t="$A/$t"
cd "$S/📦️packages/🟦️typescript" && "$B" "$t" "${@:2}"
