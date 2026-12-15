"""🔍 Compares each event g1-m20 published with the fleet head at join time, the lost/ copies, the preserved copy and the checkout."""
import hashlib, json, os, sys, urllib.parse
segment, manifest, preserved, out = sys.argv[1:5]
worktree = "/Users/ueli/Documents/semio"
events = [json.loads(line) for line in open(segment)]
wanted = {e["path"] for e in events}
fleet = {}
for line in open(manifest):
    hexpath, hlc, kind, sha = (line.rstrip("\n").split("\t") + [""])[:4]
    path = bytes.fromhex(hexpath).decode("utf-8", "surrogateescape")
    if path in wanted: fleet[path] = (hlc, kind, sha)
saved = {}
for line in open(os.path.join(preserved, "SHA256SUMS.tsv")):
    sha, label, quoted = line.rstrip("\n").split("\t")
    path = urllib.parse.unquote(quoted)
    if path in wanted: saved[path] = (sha, label)
def digest(file):
    try: return hashlib.sha256(open(file, "rb").read()).hexdigest()
    except OSError: return "-"
lost = os.path.join(worktree, ".cache/f/lost")
copies = {}
for hlc in os.listdir(lost):
    for path in wanted:
        file = os.path.join(lost, hlc, path)
        if os.path.exists(file): copies.setdefault(path, []).append((hlc, digest(file)))
rows = []
for e in events:
    p = e["path"]
    f = fleet.get(p, ("-", "-", "-"))
    rows.append({"hlc": e["hlc"], "path": p, "published": e.get("sha256"), "base": e.get("base"), "reassert": e.get("reassert", False),
                 "fleetAtJoin": {"hlc": f[0], "kind": f[1], "sha": f[2]}, "baseIsFleetAtJoin": e.get("base") == f[2],
                 "preserved": saved.get(p), "publishedIsPreserved": saved.get(p, ("",))[0] == e.get("sha256"),
                 "lost": copies.get(p, []), "checkout": digest(os.path.join(worktree, p))})
json.dump(rows, open(out, "w"), ensure_ascii=False, indent=1)
for r in rows:
    print(r["hlc"][:13], "reassert" if r["reassert"] else "new", "base=fleet" if r["baseIsFleetAtJoin"] else "base!=fleet", "pub=preserved" if r["publishedIsPreserved"] else "pub!=preserved", "lost=%d" % len(r["lost"]), "co=pub" if r["checkout"] == r["published"] else "co!=pub", r["fleetAtJoin"]["hlc"][:30], r["path"][-70:])
