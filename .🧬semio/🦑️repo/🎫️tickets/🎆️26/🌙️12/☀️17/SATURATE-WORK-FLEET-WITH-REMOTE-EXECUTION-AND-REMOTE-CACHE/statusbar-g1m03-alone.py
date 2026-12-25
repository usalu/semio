"""Which crates of the g1-m03 wave stand alone: complete, settled, and without live callers outside."""
import collections, hashlib, json, os, subprocess, sys, calendar, time
out, bun = sys.argv[1], sys.argv[2]
home = os.path.expanduser("~/.local/share/semio")
crates = json.load(open(out + "/layers.json"))["crates"]
m = json.load(open(out + "/manifest.json"))["files"]
full = {}
for line in open(home + "/unpublished-edits-2026-12-23-full/g1-m03.jsonl"):
    r = json.loads(line); full[r["path"]] = r
limit = calendar.timegm(time.strptime("2026-12-23 13:00", "%Y-%m-%d %H:%M")) * 1000
R = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
others = (R + "🤝️shared-worktree/🌿️git/", R + "🤝️shared-worktree/🔁️replica/", R + "🤝️shared-worktree/🧩️change-group/", R + "📚️library/🏗️build/🚉️land/", R + "📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/")
def short(c): return c.replace("🧰️framework/", "").replace("🛍️products/🦑️repo/🔨️modules/", "repo:").replace("/📦️packages/🦀️rust/Cargo.toml", "").replace("🔨️modules/", "")
folders = {c.split("/📦️packages/")[0] + "/": c for c in crates}
def owner(p):
    best = max((f for f in folders if p.startswith(f)), key=len, default=None)
    return folders.get(best)
files = {c: set(v["files"]) for c, v in crates.items()}
listed = {p for v in files.values() for p in v}
for p, r in full.items():
    if p not in listed and (c := owner(p)): files[c].add(p)
def read(p):
    for base in (os.path.join(out, "tree"), home + "/unpublished-edits-2026-12-23-full/g1-m03"):
        q = os.path.join(base, p)
        if os.path.isfile(q):
            stamp = m[p]["mtimeMs"] if base.endswith("tree") and p in m else full.get(p, {}).get("mtime", 0)
            return open(q, "rb").read(), stamp
    r = full.get(p)
    if r and r.get("sha256"):
        q = "/Users/Shared/semio-store/v1/blobs/%s/%s" % (r["sha256"][:2], r["sha256"])
        if os.path.isfile(q):
            body = open(q, "rb").read()
            if hashlib.sha256(body).hexdigest() == r["sha256"]: return body, r.get("mtime", 0)
    return None, 0
why = {}
differing = {}
for c, paths in files.items():
    reasons = collections.Counter(); differing[c] = []
    for p in paths:
        body, stamp = read(p)
        if body is None:
            if p in full and full[p].get("state") != "equal-hub": reasons["content not readable"] += 1
            continue
        if os.path.isfile(p) and open(p, "rb").read() == body: continue
        differing[c].append(p)
        if stamp and (stamp if stamp > 1e11 else stamp * 1000) >= limit: reasons["changed since 14:00"] += 1
        if p.startswith(others): reasons["other session's area"] += 1
    if reasons: why[c] = dict(reasons)
def git(*a): return subprocess.run(["git", "-c", "core.quotepath=false", *a], capture_output=True, check=True).stdout.decode()
manifests = [p for p in git("ls-files", "-co", "--exclude-standard", "*Cargo.toml").splitlines() if os.path.isfile(p)]
parsed = json.loads(subprocess.run([bun, "-e", "const l=JSON.parse(await Bun.stdin.text());console.log(JSON.stringify(l.map(t=>{try{return Bun.TOML.parse(t)}catch{return{}}})))"], input=json.dumps([open(p).read() for p in manifests]).encode(), capture_output=True, check=True, cwd="/").stdout)
data = dict(zip(manifests, parsed)); shared = data["Cargo.toml"]["workspace"].get("dependencies", {})
callers = collections.defaultdict(set)
for c, t in data.items():
    tables = [t.get(k, {}) for k in ("dependencies", "build-dependencies", "dev-dependencies")] + [x.get(k, {}) for x in t.get("target", {}).values() for k in ("dependencies", "build-dependencies", "dev-dependencies")]
    for table in tables:
        for name, spec in table.items():
            if not isinstance(spec, dict): continue
            p = None
            if spec.get("workspace") is True:
                ws = shared.get(name)
                if isinstance(ws, dict) and "path" in ws: p = os.path.normpath(ws["path"]) + "/Cargo.toml"
            elif "path" in spec: p = os.path.normpath(os.path.join(os.path.dirname(c), spec["path"])) + "/Cargo.toml"
            if p and p != c: callers[p].add(c)
wave = {c for c in crates if differing[c]}
take = {c for c in wave if c not in why}
dropped = {}
while True:
    bad = {}
    for c in take:
        need = [x for x in crates[c]["needs"] + crates[c]["dev"] if x in wave and x not in take and x != c]
        outside = sorted(callers.get(c, set()) - take) if os.path.isfile(c) else []
        if need: bad[c] = ("needs", need)
        elif outside: bad[c] = ("callers", outside)
    if not bad: break
    dropped.update(bad); take -= set(bad)
json.dump({"take": {c: differing[c] for c in take}, "open": why, "dropped": dropped}, open(out + "/alone.json", "w"), ensure_ascii=False, indent=1)
print("wave crates", len(wave), "| with open files", len([c for c in wave if c in why]), "| fall to callers", sum(v[0] == "callers" for v in dropped.values()), "| to needs", sum(v[0] == "needs" for v in dropped.values()), "| stand alone", len(take), "files", sum(len(differing[c]) for c in take))
for c in sorted(take): print("  ", "new" if not os.path.isfile(c) else "changed", short(c), len(differing[c]))
