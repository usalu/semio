#!/bin/sh
# usage: lane-handover.sh LANE_ID SNAPSHOT_ROOT; gives this session's warm build lane to another snapshot of the same component and removes the empty lane opened for that snapshot
set -eu
lanes=$HOME/.l/3f08/x/p-16c1dec9/m/u/l
pgrep -f 'script[.]ts components describe' >/dev/null && { echo "a components describe is running; no lane touched" >&2; exit 1; }
python3 -I - "$lanes" "$1" "$2" <<'PY'
import hashlib, json, os, shutil, sys, time
lanes, keep, root = sys.argv[1:]
want = hashlib.sha256(os.path.realpath(root).encode()).hexdigest()
path = f"{lanes}/{keep}/lane.json"
lane = json.load(open(path))
for name in os.listdir(lanes):
    other = f"{lanes}/{name}/lane.json"
    if name == keep or not os.path.isfile(other): continue
    row = json.load(open(other))
    if row["origin"] == want and row["crates"] == lane["crates"] and row["agent"] == lane["agent"]:
        shutil.rmtree(f"{lanes}/{name}"); print("removed", name)
now = int(time.time() * 1000)
lane.update(origin=want, usedMs=now, holdUntilMs=now + 1800000)
with open(path + ".tmp", "w") as out: out.write(json.dumps(lane, separators=(",", ":")) + "\n")
os.replace(path + ".tmp", path); print("lane", keep, "now belongs to", root)
PY
