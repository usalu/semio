#!/bin/zsh
# 🚦️ Several commands of this lane under one capacity grant, one after the other: batch.sh <megabytes> <script of commands>; inside, `$B`, `$S`, `$P`, `$PG`, `$A` are set and `run <tool.ts> <args…>` runs a TypeScript tool of this folder with the pinned bun.
source "${0:A:h}/env.sh"
mb="$1"; script="${2:A}"
wrapper="$PG/.batch-$$.zsh"; mkdir -p "$PG"
{ echo "source '$P/env.sh'"; echo 'run() { local t="$1"; shift; [[ "$t" == /* ]] || t="$P/$t"; (cd "$S/📦️packages/🟦️typescript" && "$B" "$t" "$@") }'; cat "$script"; } > "$wrapper"
cd "$R" && repo capacity run --memory="$mb" --cpu=1 --language=en -- zsh "$wrapper" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^Queued'
rm -f "$wrapper"
