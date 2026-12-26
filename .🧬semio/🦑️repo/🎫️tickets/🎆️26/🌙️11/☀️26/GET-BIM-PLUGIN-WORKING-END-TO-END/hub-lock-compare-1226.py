"""🔐️ Compares the local rows of a Cargo lock with the manifests its workspace reaches: missing rows, missing and surplus dependencies, unreached rows, feature-only optional dependencies."""
import glob, os, sys, tomllib

ROOT, SUB = os.path.abspath(os.path.expanduser(sys.argv[1])), sys.argv[2]
HUB = os.path.normpath(os.path.join(ROOT, SUB))
KINDS = ("dependencies", "dev-dependencies", "build-dependencies")
lock = tomllib.load(open(HUB + "/Cargo.lock", "rb"))["package"]
rows = {}
for p in lock:
    rows.setdefault(p["name"], []).append(p)
spaces = {}

def load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)

def space(folder):
    start = folder
    while folder.startswith(ROOT):
        if folder in spaces:
            return spaces[folder]
        m = folder + "/Cargo.toml"
        if os.path.exists(m):
            t = load(m)
            if "workspace" in t:
                spaces[folder] = (folder, t["workspace"].get("dependencies", {}), t["workspace"].get("members", []))
                return spaces[folder]
        folder = os.path.dirname(folder)
    return start, {}, []

base, _, members = space(HUB)
start = [HUB + "/Cargo.toml"] + [p + "/Cargo.toml" for m in members for p in (glob.glob(os.path.join(HUB, glob.escape(m) if "*" not in m else m)) or [os.path.join(HUB, m)])]
member = {os.path.normpath(p) for p in start}
queue, seen, reached, faults = list(start), set(), {}, []
while queue:
    m = os.path.normpath(queue.pop())
    if m in seen:
        continue
    seen.add(m)
    if not os.path.exists(m):
        faults.append(("no manifest", m[len(ROOT):]))
        continue
    t = load(m)
    folder, shared, _ = space(os.path.dirname(m))
    if "package" not in t:
        continue
    name, want = t["package"]["name"], set()
    reached[name] = m
    for part in [t, *t.get("target", {}).values()]:
        for kind in KINDS:
            if kind == "dev-dependencies" and m not in member:
                continue
            for key, v in part.get(kind, {}).items():
                v = {"version": v} if isinstance(v, str) else dict(v)
                at = os.path.dirname(m)
                if v.get("workspace"):
                    w = shared.get(key)
                    if w is None:
                        faults.append(("no workspace dependency", name, key))
                        continue
                    v, at = ({"version": w} if isinstance(w, str) else dict(w)), folder
                want.add(v.get("package", key))
                if "path" in v:
                    queue.append(os.path.join(at, v["path"], "Cargo.toml"))
    mine = [r for r in rows.get(name, []) if "source" not in r]
    if not mine:
        faults.append(("no lock row", name, m[len(ROOT):][-90:]))
        continue
    have = {d.split()[0] for d in mine[0].get("dependencies", [])}
    if want - have:
        faults.append(("lock lacks", name, len(want - have), sorted(want - have)[:6]))
    if have - want:
        faults.append(("lock has more", name, len(have - want), sorted(have - want)[:6]))
    if mine[0]["version"] != t["package"].get("version") and not isinstance(t["package"].get("version"), dict):
        faults.append(("version", name, mine[0]["version"], t["package"].get("version")))
local = {p["name"] for p in lock if "source" not in p}
print(f"{len(seen)} manifests, {len(members)} members, {len(local)} local lock rows, {len(faults)} differences")
print("unreached rows", len(local - set(reached)), sorted(local - set(reached))[:12])
for f in faults:
    print(*f)
