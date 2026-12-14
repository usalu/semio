#!/bin/zsh
# 📦️ Several tool runs under one capacity grant: `batch.sh <MB> <name> < lines`. The lines are zsh; `run <tool.ts> <args…>` runs a bun tool, `$TRY` is the folder of the trial copies, `$H` the humans of the catalog. The log stays in `$LG/log/<name>.log`.
source "${0:A:h}/env.sh"
mb="$1"; name="$2"
mkdir -p "$LG/log" "$LG/try"
{ echo "source '$L/env.sh'; TRY='$LG/try'; H=\"\$C/👤️humans\"; run() { zsh \"\$A/run.sh\" \"\$@\" 2>&1 }"; cat } > "$LG/log/$name.zsh"
cd "$R" && repo capacity run --memory="$mb" --cpu=1 --language=en -- zsh "$LG/log/$name.zsh" > "$LG/log/$name.log" 2>&1
grep -v '^Run 2026\|^\[capacity\]\|^Queued' "$LG/log/$name.log"
