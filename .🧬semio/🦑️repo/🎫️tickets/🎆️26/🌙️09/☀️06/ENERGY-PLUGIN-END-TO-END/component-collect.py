"""Copies the described energy component and the wasm rlibs of the energy and framework crates of one snapshot's build lane out of the lane image.
usage: python3 -I component-collect.py SNAPSHOT_ROOT COMPONENT_DIR SYMBOLS_DIR [LIMIT_GIB]"""
import glob, hashlib, json, os, shutil, sys
root, component, symbols = sys.argv[1:4]
limit = float(sys.argv[4] if len(sys.argv) > 4 else 6) * 2**30
machine = os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m")
origin = hashlib.sha256(os.path.realpath(root).encode()).hexdigest()
lanes = [os.path.dirname(f) for f in glob.glob(machine + "/u/l/*/lane.json") if json.load(open(f)).get("origin") == origin]
if not lanes: sys.exit("no build lane belongs to " + root)
found, rlibs = [], {}
for lane in lanes + [machine + "/components"]:
    for folder, _, names in os.walk(lane):
        for name in names:
            path = os.path.join(folder, name)
            if name == "semio_hub_energy_component.wasm": found.append(path)
            if name.endswith(".rlib") and "wasm32-wasip2" in path:
                crate = name[3:].rsplit("-", 1)[0]
                if "energy" in crate or crate.startswith("semio_") and not crate.startswith("semio_s_"):
                    if crate not in rlibs or os.path.getmtime(path) > os.path.getmtime(rlibs[crate]): rlibs[crate] = path
if not found: sys.exit("no semio_hub_energy_component.wasm in " + ", ".join(lanes))
os.makedirs(component, exist_ok=True)
newest = max(found, key=os.path.getmtime)
shutil.copy2(newest, component)
print("[collect] component", os.path.getsize(newest), "bytes from", newest)
os.makedirs(symbols, exist_ok=True)
total = copied = 0
for crate, path in sorted(rlibs.items(), key=lambda row: ("energy" not in row[0], row[0])):
    size = os.path.getsize(path)
    if total + size > limit: continue
    shutil.copy2(path, symbols)
    total += size; copied += 1
print(f"[collect] {copied} of {len(rlibs)} rlibs, {total / 2**30:.1f} GiB, in {symbols}")
