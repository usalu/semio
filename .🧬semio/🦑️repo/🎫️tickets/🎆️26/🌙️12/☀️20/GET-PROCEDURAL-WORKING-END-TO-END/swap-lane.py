"""🔁️ Leaves only the lane of one component in the 12 GB compiler image: other lanes move to the main disk, a parked lane of the component comes back, lanes of published components are dropped, except procedural's, which is rebuilt most. Usage: swap-lane.py <crate> <groups-done file>"""
import json, os, shutil, subprocess, sys
crate, done = sys.argv[1], {line.strip() for line in open(sys.argv[2], encoding="utf-8")}
image, aside = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m/u/l"), os.path.expanduser("~/Library/Caches/semio/parked-lanes")
os.makedirs(aside, exist_ok=True)
def crates(lane):
    try: return json.load(open(os.path.join(lane, "lane.json"), encoding="utf-8"))["crates"]
    except (OSError, ValueError, KeyError): return []
def published(name):
    name = name.removeprefix("semio-hub-").removeprefix("semio-s-plugin-").removesuffix("-component") if hasattr(str, "removeprefix") else name.replace("semio-hub-", "").replace("semio-s-plugin-", "").replace("-component", "")
    return {"playbook-procedural": "playbook-module-procedural"}.get(name, name if name in ("procedural", "flow", "playbook") else name.replace("flow-", "flow-extension-", 1)) in done
def move(source, target):
    subprocess.run(["ditto", source, target + ".part"], check=True); os.rename(target + ".part", target); shutil.rmtree(source)
for base in (image, aside):
    for name in sorted(os.listdir(base)):
        lane = os.path.join(base, name); held = crates(lane)
        if not name.startswith("p") or not held: continue
        if held != [crate] and held != ["semio-hub-procedural-component"] and all(published(one) for one in held): shutil.rmtree(lane); print("dropped", name, held)
        elif base == image and held != [crate]: move(lane, os.path.join(aside, name)); print("parked", name, held)
        elif base == aside and held == [crate]: move(lane, os.path.join(image, name)); print("back", name, held)
