"""Put the new crates' module folders of the g1-m03 copy into the web/tui stage."""
import calendar, hashlib, json, os, sys, time, collections
out = sys.argv[1]; home = os.path.expanduser("~/.local/share/semio"); stage = home + "/g1m03-web-tui-stage"
need = json.load(open(out + "/console-need.json"))
full = {}
for line in open(home + "/unpublished-edits-2026-12-23-full/g1-m03.jsonl"):
    r = json.loads(line); full[r["path"]] = r
m = json.load(open(out + "/manifest.json"))["files"]
limit = calendar.timegm(time.strptime("2026-12-23 13:00", "%Y-%m-%d %H:%M")) * 1000
new = need["rows"]["new"]
folder = lambda c: c.split("/📦️packages/")[0] + "/"
folders = [folder(c) for c in need["edges"]]
def owner(p): return max((f for f in folders if p.startswith(f)), key=len, default=None)
wanted = {folder(c) for c in new}
names = {p for p in list(m) + list(full) if owner(p) in wanted} | {p for p in list(m) + list(full) if p.startswith("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🦀️") or p.startswith("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📖️texts/")}
def read(p):
    q = os.path.join(out, "tree", p)
    if os.path.isfile(q): return open(q, "rb").read(), m.get(p, {}).get("mtimeMs", 0)
    r = full.get(p, {})
    q = home + "/unpublished-edits-2026-12-23-full/g1-m03/" + p
    if not os.path.isfile(q) and r.get("sha256"):
        q = "/Users/Shared/semio-store/v1/blobs/%s/%s" % (r["sha256"][:2], r["sha256"])
    if not os.path.isfile(q): return None, 0
    body = open(q, "rb").read()
    if r.get("sha256") and hashlib.sha256(body).hexdigest() != r["sha256"]: return None, 0
    stamp = r.get("mtime", 0); return body, stamp if stamp > 1e11 else stamp * 1000
s = json.load(open(stage + "/stage.json")); missing, recent, live, added = [], [], [], 0
for p in sorted(names):
    if "🗑️generated" in p or "/target/" in p: continue
    body, stamp = read(p)
    if body is None: missing.append(p); continue
    if os.path.isfile(p):
        if open(p, "rb").read() != body: live.append(p)
        continue
    if stamp >= limit: recent.append(p)
    os.makedirs(os.path.dirname(stage + "/tree/" + p), exist_ok=True); open(stage + "/tree/" + p, "wb").write(body); s["bases"][p] = None; added += 1
json.dump(s, open(stage + "/stage.json", "w"), ensure_ascii=False, indent=1)
print("added", added, "missing", len(missing), "recent", len(recent), "differs-on-live", len(live))
for label, rows in (("missing", missing), ("recent", recent), ("live", live)):
    for p in rows[:20]: print(" ", label, p.split("modules/")[-1])
