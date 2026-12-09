#!/usr/bin/env bash
# 🛟️ Rebuilds a lost JavaScript dependency generation in place from the frozen lock when the repo front door cannot start without it.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
gen="${1:?generation directory name required}"
root="$PWD"; store="$root/.cache/b/d/m/j/$gen"
[ -n "$gen" ] && [ -d "$root/.cache/b/d/m" ] || { echo "dependency store not mounted"; exit 1; }
[ ! -e "$store/node_modules" ] || { echo "generation already has node_modules"; exit 1; }
mkdir -p "$store"
cp package.json bun.lock bunfig.toml "$store/"
python3 - "$root" "$store" <<'PY'
import json,os,shutil,sys
root,store=sys.argv[1],sys.argv[2]
d=json.load(open(os.path.join(root,"package.json")))
for w in d["workspaces"]:
  src=os.path.join(root,w,"package.json");dst=os.path.join(store,w,"package.json")
  os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(src,dst)
for p in d.get("patchedDependencies",{}).values():
  dst=os.path.join(store,p);os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copyfile(os.path.join(root,p),dst)
PY
cd "$store"
bun install --frozen-lockfile
ls node_modules | wc -l
