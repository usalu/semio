#!/bin/sh
# 🧾️ Asks cargo on a rehearsal copy whether the workspace loads and the lock holds, offline and without dependencies of the registry: sh load-workspace.sh <copy>
cd "$1" || exit 1
export RUSTC=rustc RUSTC_WRAPPER= CARGO_NET_OFFLINE=true
cargo metadata --format-version 1 --no-deps --offline > "$1.metadata.json" 2> "$1.metadata.err"; echo "metadata --no-deps: $?"; tail -6 "$1.metadata.err"
cargo update --workspace --locked --offline > "$1.update.log" 2>&1; echo "update --workspace --locked: $?"; tail -8 "$1.update.log"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print(len(d["workspace_members"]), "members;", [p["name"] for p in d["packages"] if "developer-tools" in p["name"]])' "$1.metadata.json"
