#!/bin/sh
# 🧾️ Rehearses every step up to and including turn 12 on a copy and asks cargo to load the workspace, offline and locked: sh prove-manifests.sh <tree> <base> <work>
here="$(cd "$(dirname "$0")" && pwd)"
ticket="$(dirname "$(dirname "$here")")"
"$1/.venv/bin/python" -I "$ticket/rehearsal/rehearse.py" "$2" "$3" "$ticket/rehearsal/steps.json" --until 13 | grep -E "turn 12|FAILED|parse:|changed files" | head -30
cd "$3" || exit 1
echo "== cargo metadata --locked --offline"
RUSTC=rustc RUSTC_WRAPPER= CARGO_NET_OFFLINE=true cargo metadata --format-version 1 --locked --offline > "$3.metadata.json" 2> "$3.metadata.err"
echo "exit $?"
tail -12 "$3.metadata.err"
"$1/.venv/bin/python" -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print(len(d["workspace_members"]), "members;", [p["name"] for p in d["packages"] if p["name"]=="semio-framework-repo-developer-tools"])' "$3.metadata.json"
