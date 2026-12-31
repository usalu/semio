#!/bin/sh
# 🧱️ One named job of my block on g1-m17; remote-exec gives the word for each. Usage: sh block-on-m17.sh gltf|renderer|apps|process3d
cd "$(dirname "$0")" || exit 9; G="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf"
r(){ d="$(grep -oE 'source=[0-9a-f]{64}' "🗑️generated/carried-$1-lib-send.log" | tail -1 | cut -d= -f2)"; [ ${#d} = 64 ] || { echo "$1: no digest"; exit 9; }; sh on-m17.sh "$1" "$2" "$3" lib "$d"; e=$?; sh disk-of-m17.sh; exit $e; }
case "$1" in
gltf) r whole-10-gltf "$G" semio-s-artifact-stdio-gltf-editor;;
renderer) r whole-12-renderer . semio-renderer-wgpu-frame-actions,semio-renderer-wgpu-shell-pointer;;
apps) r whole-12-apps "🌎️hub" "$(grep ^apps whole-12.tsv | cut -f3)";;
process3d) r lock-5-process "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d" "$(cut -f3 lock-samples-5.tsv)";;
*) echo "gltf, renderer, apps or process3d"; exit 2;;
esac
