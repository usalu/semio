#!/bin/zsh
# usage: rt-sweep.sh <outdir>  ; runs each replica test file with bun, 3 parallel
out="$1"; mkdir -p "$out"
root="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
export SEMIO_LANGUAGE=en SEMIO_TEST_ARTIFACT_DIR="$out/art"; mkdir -p "$SEMIO_TEST_ARTIFACT_DIR"
cd "$root"
find . -path '*🧪️tests/*' \( -name '*.ts' \) | /usr/bin/grep -v '🌪️\|🧫️\|🏁️race\|node_modules\|🧬️child\|🧬️daemon\|🧬️launcher' | sort | \
 xargs -P 3 -I{} zsh -c 'f="{}"; n=$(echo "$f" | md5 -q); (cd "$(dirname "$f")" && timeout 900 bun test "./$(basename "$f")" > "'$out'/$n.log" 2>&1; echo "$? $f" >> "'$out'/summary.txt") '
echo finished >> "$out/summary.txt"
