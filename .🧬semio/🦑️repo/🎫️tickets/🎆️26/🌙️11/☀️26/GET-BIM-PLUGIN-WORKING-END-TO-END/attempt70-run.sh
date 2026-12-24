#!/bin/sh
# usage: attempt70-run.sh [snapshot-root]   describes bim from the frozen attempt-70 sources in the warm lane of attempt 70
#        attempt70-run.sh live              gives that lane back to the live tree
# The lane pool keys a lane by the hash of its source root; snapshot-rebase then re-points the dep-info.
set -eu
repo=/Users/ueli/Documents/semio
lane=$HOME/.l/3f08/x/p-16c1dec9/m/u/l/p98b9ae/lane.json
root=${1:-$HOME/.l/3f08/c/d56a0bc787ee}
target=$root
[ "$root" = live ] && target=$repo
if pgrep -f 'script[.]ts components describe' >/dev/null; then echo "a components describe is still running; not touching its lane" >&2; exit 1; fi
python3 -I - "$lane" "$target" <<'PY'
import hashlib, json, os, sys
path, root = sys.argv[1], os.path.realpath(sys.argv[2])
lane = json.load(open(path))
lane["origin"] = hashlib.sha256(root.encode()).hexdigest()
with open(path + ".tmp", "w") as out:
    out.write(json.dumps(lane, separators=(",", ":")) + "\n")
os.replace(path + ".tmp", path)
print("lane", lane["id"], "now belongs to", root)
PY
[ "$root" = live ] && exit 0
cd "$repo"
SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=prototype exec repo ./📜️script.ts components describe bim --snapshot-root "$root"
