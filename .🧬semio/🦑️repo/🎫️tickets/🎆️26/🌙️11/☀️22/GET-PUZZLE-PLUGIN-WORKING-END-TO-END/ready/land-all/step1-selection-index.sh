#!/usr/bin/env bash
# 🎯️ Step 1 of land-all-dec13: the shared selection-index framework crate, its member entry, its build owner and the framework lock. Usage: step1-selection-index.sh check | save
set -eu
here=$(cd "$(dirname "$0")" && pwd); root=${LAND_ROOT:-$(git -C "$here" rev-parse --show-toplevel)}
src=$here/../engine-crates/selection-index/🔎️selection-index
dst=$root/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index
member='    "🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust",'
anchor='    "🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/📦️packages/🦀️rust",'
if [ "$1" = check ]; then
  [ ! -e "$dst" ] || { echo "BASE MISMATCH $dst exists"; exit 1; }
  grep -qxF "$anchor" "$root/🧰️framework/Cargo.toml" || { echo "ANCHOR MISSING framework member"; exit 1; }
  grep -q '"name": "@semio-tech/replication-retained-span-rs"' "$root/📋️build-owners.json" || { echo "ANCHOR MISSING build owner"; exit 1; }
  echo "step1 bases ok"; exit 0
fi
mkdir -p "$dst" && cp -r "$src/." "$dst/"
python3 -I - "$root" "$member" "$anchor" <<'PY'
import sys,pathlib
root,member,anchor=pathlib.Path(sys.argv[1]),sys.argv[2],sys.argv[3]
p=root/"🧰️framework/Cargo.toml"; t=p.read_text()
if member not in t: p.write_text(t.replace(anchor,member+"\n"+anchor,1))
p=root/"📋️build-owners.json"; t=p.read_text()
name='"@semio-tech/replication-retained-selection-index-rs"'
if name not in t:
    r="🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust"
    entry='    {\n      "name": %s,\n      "root": "%s",\n      "manifest": "%s/📋️project.json",\n      "packages": []\n    },\n'%(name,r,r)
    a='    {\n      "name": "@semio-tech/replication-retained-span-rs",'
    assert a in t
    p.write_text(t.replace(a,entry+a,1))
PY
