"""Mirrors buildSpatialStatelyMachineViewForSpec (✏️editor/⚙️engine/🎰️stately/🟦️.ts) in Python: rebuilds 📚️examples/⚙️machine/🔣️.json from the authored interaction assets, so every label carries the authored en/de matrix (no translation is invented here)."""
import json, re, sys, glob
R = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad"
SUB = R + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
MP = R + "/📚️examples/⚙️machine/🔣️.json"
defs = {}; acts = {}
for p in glob.glob(SUB + "/**/*.json", recursive=True):
    if "🧪️tests" in p or "node_modules" in p: continue
    try: d = json.load(open(p, encoding="utf-8"))
    except Exception: continue
    if isinstance(d, dict) and d.get("schema") == "spatial.interaction": defs.setdefault(d["id"], d)
    if isinstance(d, dict) and d.get("schema") == "spatial.action": acts.setdefault(d["id"], d)
doc = json.load(open(MP, encoding="utf-8"))
def edges_of(d):
    out = []
    for st in d["machine"]["states"]:
        for ev in st.get("on", []) or []:
            for i, tr in enumerate(ev["transitions"]):
                e = {"from": st["name"], "to": tr.get("target") or st["name"], "on": ev["event"], "branch": i, "guard": tr.get("guard"), "transient": bool(tr.get("transient"))}
                if tr.get("key"): e["key"] = tr["key"]
                if tr.get("label"): e["label"] = tr["label"]
                out.append(e)
    return out
def states_of(d):
    out = []
    for st in d["machine"]["states"]:
        s = {"id": st["name"], "final": bool(st.get("final"))}
        acc = (st.get("selection") or {}).get("accept")
        if acc: s["selectionAccept"] = list(acc)
        out.append(s)
    return out
def mermaid(iid, title, states, edges):
    slug = re.sub(r"[^\w]+", "_", iid)
    sid = lambda s: slug + "__" + re.sub(r"[^\w]+", "_", s)
    esc = lambda s: s.replace('"', "'")
    L = ["flowchart TB", f'  subgraph sub_{slug} ["{esc(title)}"]']
    for s in states: L.append(f'    {sid(s["id"])}["{esc(s["id"])}{esc(" (final)" if s["final"] else "")}"]')
    for e in edges:
        el = e["on"]
        if e["guard"]: el += f' [{e["guard"]}]'
        if e.get("key"): el += f' key:{e["key"]}'
        if e["transient"]: el += " ·transient"
        L.append(f'    {sid(e["from"])} -->|"{esc(el)}"| {sid(e["to"])}')
    L.append("  end")
    return "\n".join(L)
changed = []; plain = 0
for m in doc["machines"]:
    iid = m["interactionId"]; d = defs.get(iid)
    if d:
        title_en = m["mermaid"].split('["', 1)[1].split('"]', 1)[0].rsplit(f" ({iid})", 1)[0]
        old = (m["states"], [{k: v for k, v in e.items() if k != "label"} for e in m["edges"]], m["mermaid"])
        m["label"] = d["label"]; m["interactionVersion"] = d["version"]
        m["states"] = states_of(d); m["edges"] = edges_of(d)
        m["mermaid"] = mermaid(iid, f'{title_en} ({iid})', m["states"], m["edges"])
        new = (m["states"], [{k: v for k, v in e.items() if k != "label"} for e in m["edges"]], m["mermaid"])
        if old != new: changed.append(iid)
    elif iid in acts:
        a = acts[iid]; m["label"] = a["label"]
        for e in m["edges"]:
            if "label" in e: e["label"] = a["label"]
    else: print("NO SOURCE", iid)
doc["mermaidCombined"] = "\n\n".join(m["mermaid"] for m in doc["machines"])
left = [1 for m in doc["machines"] for x in [m] + m["edges"] if isinstance(x.get("label"), str)]
print("structurally changed from stale snapshot:", changed, "plain labels left:", len(left))
if "--write" in sys.argv:
    json.dump(doc, open(MP, "w", encoding="utf-8"), ensure_ascii=False, indent=2); open(MP, "a").write("\n")
