#!/bin/bash
# ♻️ Seals a capture that is another capture plus one checked overlay: interim-reseal.sh <base capture> <overlay json>
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; base="$1"; overlay="$2"; tree="$HOME/.l/3f08/interim27"
[ -f "$base/.snapshot.rows" ] || { echo "base capture missing: $base" >&2; exit 2; }
[ ! -e "$tree" ] || { chmod -R u+w "$tree"; rm -rf "$tree"; }
cp -c -R -p "$base" "$tree"; chmod -R u+w "$tree"; rm -f "$tree/.snapshot.rows" "$tree/.snapshot.json"
python3 -I - "$overlay" "$tree" <<'PY'
import json, os, sys
for name, text in json.load(open(sys.argv[1], encoding="utf-8"))["files"].items():
    path = os.path.join(sys.argv[2], name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)
PY
KEEP=0 NEXT="$tree" FIRST="$base" LOCKS=none RECORD=interim-sealed.txt repo capacity run --memory=1024 --cpu=2 -- python3 "$ticket/second-build/base27.py"
sealed="$(cat "$ticket/second-build/interim-sealed.txt")"
[ "$sealed" != "$base" ] || { echo "not sealed" >&2; exit 3; }
nohup bash "$ticket/hold-copy.sh" "$sealed" > /dev/null 2>&1 &
chmod -R u+w "$tree"; rm -rf "$tree"
echo "SEALED ${sealed##*/} (held)"
