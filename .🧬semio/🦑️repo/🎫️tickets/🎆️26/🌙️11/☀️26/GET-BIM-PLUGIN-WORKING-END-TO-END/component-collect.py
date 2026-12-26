"""Copies the described BIM component and the wasm rlibs of the BIM and framework crates of one snapshot's build lane out of the lane image,
and keeps what a later relink needs in ~/.frz/bim-lane-NAME.tar.gz: every .rlib, .rmeta and .dylib of the lane (external crates included), the unit graph, the cargo log
and the calls recorded by record-calls.py (relink-one-crate.md). Skipped below KEEP_FLOOR_GIB (default 18) free; BIM_BUILD_IMAGE and BIM_CALLS override the places.
usage: python3 -I component-collect.py SNAPSHOT_ROOT COMPONENT_DIR SYMBOLS_DIR [LIMIT_GIB]"""
import glob, hashlib, json, os, re, shutil, sys, tarfile, time
root, component, symbols = sys.argv[1:4]
limit = float(sys.argv[4] if len(sys.argv) > 4 else 6) * 2**30
machine = os.environ.get("BIM_BUILD_IMAGE") or os.path.expanduser("~/.l/3f08/x/p-16c1dec9/m")
origin = hashlib.sha256(os.path.realpath(root).encode()).hexdigest()
lanes = [os.path.dirname(f) for f in glob.glob(machine + "/u/l/*/lane.json") if json.load(open(f)).get("origin") == origin]
if not lanes: sys.exit("no build lane belongs to " + root)
found, rlibs = [], {}
for lane in lanes + [machine + "/components"]:
    for folder, _, names in os.walk(lane):
        for name in names:
            path = os.path.join(folder, name)
            if name == "semio_hub_bim_component.wasm": found.append(path)
            if name.endswith(".rlib") and "wasm32-wasip2" in path:
                crate = name[3:].rsplit("-", 1)[0]
                if "bim" in crate or crate.startswith("semio_") and not crate.startswith("semio_s_"):
                    if crate not in rlibs or os.path.getmtime(path) > os.path.getmtime(rlibs[crate]): rlibs[crate] = path
if not found: sys.exit("no semio_hub_bim_component.wasm in " + ", ".join(lanes))
os.makedirs(component, exist_ok=True)
newest = max(found, key=os.path.getmtime)
shutil.copy2(newest, component)
print("[collect] component", os.path.getsize(newest), "bytes from", newest)
channel = re.search(r"pub const CHANNEL_VERSION: u32 = (\d+);", open(os.path.join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs"), encoding="utf-8").read())[1]
open(os.path.join(component, "channel-version"), "w").write(channel + "\n")
print("[collect] app channel", channel)
described = "🌎️hub/🧩️compositions/🏙️bim/🧩️component/"
live = os.environ.get("BIM_LIVE_TREE") or os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
for name in ("🔣️.json", "🛂️.descriptor.semio"):
    source, target = os.path.join(live, described + name), os.path.join(component, "root", described + name)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copy2(source, target)
    print("[collect] descriptor", name, os.path.getsize(source), "bytes, written", time.strftime("%F %T", time.localtime(os.path.getmtime(source))))
os.makedirs(symbols, exist_ok=True)
total = copied = 0
for crate, path in sorted(rlibs.items(), key=lambda row: ("bim" not in row[0], row[0])):
    size = os.path.getsize(path)
    if total + size > limit: continue
    shutil.copy2(path, symbols)
    total += size; copied += 1
print(f"[collect] {copied} of {len(rlibs)} rlibs, {total / 2**30:.1f} GiB, in {symbols}")

def keep():
    name = os.path.basename(component.rstrip("/")).removeprefix("bim-component-")
    target = os.path.join(os.path.dirname(os.path.abspath(component)), "bim-lane-" + name + ".tar.gz")
    free, floor = shutil.disk_usage(os.path.dirname(target)).free / 2**30, float(os.environ.get("KEEP_FLOOR_GIB", "18"))
    if free < floor:
        print(f"[collect] lane NOT kept: {free:.0f} GiB free, {floor:.0f} needed; no relink of one crate will be possible")
        return
    newest_of = lambda pattern: max(glob.glob(pattern), key=os.path.getmtime, default=None)
    graph = newest_of(machine + "/components/runs/*/l/unit-graph-*.json")
    calls = os.environ.get("BIM_CALLS") or newest_of(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated", "components-*.calls"))
    count = size = 0
    with tarfile.open(target + ".partial", "w:gz", compresslevel=1) as archive:
        def add(path, held):
            nonlocal count, size
            archive.add(path, held, recursive=False)
            count += 1
            size += os.path.getsize(path)
        for lane in lanes:
            for folder, folders, names in os.walk(lane):
                folders[:] = [each for each in folders if each != "incremental"]
                for each in names:
                    path = os.path.join(folder, each)
                    if each.endswith((".rlib", ".rmeta", ".dylib")) or folder == lane and each.startswith("lane."):
                        add(path, "lane/" + os.path.basename(lane) + "/" + os.path.relpath(path, lane))
        for source, held in ((graph and os.path.dirname(graph), "run"), (calls, "calls")):
            for folder, _, names in os.walk(source or os.devnull):
                for each in names:
                    add(os.path.join(folder, each), held + "/" + os.path.relpath(os.path.join(folder, each), source))
        facts = os.path.join(component, "lane.json")
        json.dump({"snapshot": os.path.realpath(root), "lanes": lanes, "image": machine, "unitGraph": graph, "calls": calls}, open(facts, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
        add(facts, "facts.json")
    os.replace(target + ".partial", target)
    missing = [what for what, value in (("unit graph", graph), ("recorded calls", calls and glob.glob(calls + "/*/call.json"))) if not value]
    print(f"[collect] lane kept: {count} files, {size / 2**30:.1f} GiB, {os.path.getsize(target) / 2**30:.2f} GiB packed, in {target}" + (f"; MISSING: {', '.join(missing)}" if missing else ""))

keep()
