#!/usr/bin/env python3
"""🧷️ norm-old-files-stage.py: lays the stage `norm-old-files-stay-until-decided-stage` from the saved copies: old norm files that the hub lacks and the other machines still have, so that a restart of the hub's sync cannot send their deletion. Files that would do harm on live, or that something reads by listing a folder, stay out and are named. Every content is compared with the shared record itself (newest whole snapshot, then every later line). Writes only the stage and the list beside this script."""
import collections, glob, hashlib, json, os, re, shutil
H = os.path.expanduser("~/.local/share/semio/"); L = "/Users/ueli/Documents/semio/"; S = "/Users/Shared/semio-store/v1/"; HERE = os.path.dirname(os.path.abspath(__file__))
W = H + "waiting-deletions-saved-2026-12-30/"; NAME = "norm-old-files-stay-until-decided-stage"
saved = {r["path"]: r.get("sha256") for r in json.load(open(W + "index.json"))}
wait = {l.rstrip("\n").split("\t")[-1] for l in open(HERE + "/hub-waiting-deletions-2026-12-30.tsv")}
paths = sorted(p for p in json.load(open(H + "m08-norm-CHECK-stage/stage.json"))["deletes"] if p in wait)
def why(p):
    if p.endswith("project.json"): return "second project with the name of a live one: breaks the project graph"
    if p.endswith("/Cargo.toml"): return "Cargo.toml that is no member of the workspace; the package search takes every Cargo.toml"
    if "/🧬️mutations/" in p: return "folder is read whole (schema check, program matrix, norm tests): an old mutation would count again"
    if "/🧫️fixtures/" in p: return "test data in a folder that tests may read whole"
    if "/📦️packages/" in p: return "belongs to a package that is left out"
    if p.endswith("🧪️tests/🔬️rust-package-commands/🟦️.ts"): return "a test that a run by folder would start"
    return None
record = {}
newest = max((f for f in glob.glob(S + "snapshots/*/*.json") if "/._" not in f), key=lambda f: int(os.path.basename(f).split("-")[0])); base = int(os.path.basename(newest).split("-")[0])
text = open(newest, encoding="utf8").read()
for p in paths:
    at = text.find(json.dumps(p, ensure_ascii=False) + ":{")
    if at >= 0: record[p] = json.JSONDecoder().raw_decode(text, at + len(json.dumps(p, ensure_ascii=False)) + 1)[0]
del text
wanted = set(paths)
for f in glob.glob(S + "origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f) * 1000 < base: continue
    for l in open(f, errors="replace"):
        if "norm/" not in l: continue
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("path") in wanted and d["hlc"] > record.get(d["path"], {"hlc": ""})["hlc"]: record[d["path"]] = d
out, put, rows = H + NAME, [], []
if os.path.isdir(out): shutil.rmtree(out)
for p in paths:
    r = record.get(p, {}); sha = r.get("sha256"); file = W + "texts/" + (saved.get(p) or "-"); reason = why(p); state = r.get("operation", "unknown")
    if state == "delete": reason = "its deletion has gone out already" + ("; besides: " + reason if reason else "")
    elif os.path.lexists(L + p): reason = "is on live"
    elif not os.path.isfile(file) or hashlib.sha256(open(file, "rb").read()).hexdigest() != sha: reason = "saved content differs from the record"
    rows.append((p, state, (sha or "")[:12], reason or "in the stage"))
    if reason: continue
    os.makedirs(os.path.dirname(f"{out}/tree/{p}"), exist_ok=True); shutil.copyfile(file, f"{out}/tree/{p}"); put.append(p)
json.dump({"version": 1, "id": NAME, "lane": "agent", "title": "Old norm files stay on the hub until the user has decided about them: a restart of the sync cannot send their deletion", "bases": {p: None for p in put}, "deletes": []}, open(out + "/stage.json", "w"), ensure_ascii=False, indent=1)
open(HERE + "/norm-old-files-2026-12-30.tsv", "w").write("".join("\t".join((r[3], r[1], r[2], r[0])) + "\n" for r in rows))
for k, n in collections.Counter(r[3] for r in rows).most_common(): print(n, k)
print("stage", len(put), "files;", collections.Counter(p.rsplit(".", 1)[-1] for p in put))
