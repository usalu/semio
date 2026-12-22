import json, os, time, collections
R = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated/publish") + "/heads.json"))["rows"]
t = lambda ms: time.strftime("%d %H:%M", time.localtime(ms / 1000))
def cls(r):
    if r["op"] is None: return "never-published"
    if r["op"] == "delete": return "both-deleted" if r["local"] is None else "published-delete"
    if r["local"] is None: return "published-put-we-lack" if r["git"] != " D" else "we-deleted"
    if r["pub"] == r["headsha"]: return "published=HEAD"
    return "published!=HEAD"
c = collections.defaultdict(list)
for r in R: c[cls(r)].append(r)
for k, v in c.items():
    print("==", k, len(v))
    if k in ("never-published", "published=HEAD"): continue
    for r in v:
        ms = int(r["hlc"].split("-")[0])
        print("  ", r["git"], r["path"].replace("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout", "L").replace("🧰️framework/🔨️modules/🔲️pixels", "P"), "| pub", t(ms), r["hlc"].split("-")[2], (r["pub"] or "")[:8], "| local", r["mtime"] and t(r["mtime"]), (r["local"] or "")[:8], "| head", (r["headsha"] or "")[:8], "| base", (r["base"] or "")[:8])
