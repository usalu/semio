import json, os, sys, collections
PLUGIN = sys.argv[1]
STD = os.path.join(PLUGIN, "🗿️artifacts/📐️cad/🏅️standards/🔖️1")
out = []
def w(s=""): out.append(str(s))

def load_all(base):
    res = []
    for dp, dn, fn in os.walk(base):
        if "node_modules" in dp: continue
        for f in fn:
            if f.endswith(".json"):
                p = os.path.join(dp, f)
                try: res.append((p, json.load(open(p, encoding="utf-8"))))
                except Exception as e: res.append((p, e))
    return res

std = load_all(STD)
plug = load_all(PLUGIN)
w("## Counts under standards/1 by schema")
c = collections.Counter(str(d.get("schema")) if not isinstance(d.get("schema"), str) else d.get("schema") for p, d in std if isinstance(d, dict) and d.get("schema") is not None)
for k, v in sorted(c.items(), key=lambda x: str(x[0])): w(f"{k}: {v}")
w("")
w("## Per modelDefinition folder")
mdroot = None
for p, d in std:
    if isinstance(d, dict) and d.get("schema") == "spatial.modelDefinition":
        w(f"- {d['id']} ({os.path.dirname(p)})")
w("")
w("## Schema by path kind (std)")
kinds = collections.Counter()
for p, d in std:
    if isinstance(d, dict) and isinstance(d.get("schema"), str):
        kinds[(d["schema"], os.path.basename(os.path.dirname(p)))] += 1
for k, v in sorted(kinds.items(), key=lambda x: (x[0][0], x[0][1])): w(f"{k[0]} @ {k[1]}: {v}")
w("")

defs = collections.defaultdict(list)
for p, d in plug:
    if isinstance(d, dict) and isinstance(d.get("schema"), str) and "id" in d:
        defs[d["id"]].append((d["schema"], p))
w("## Duplicate ids across plugin (same id, several files)")
for k, v in sorted(defs.items()):
    if len(v) > 1:
        w(f"- {k}: " + "; ".join(f"{s} {os.path.relpath(p, PLUGIN)}" for s, p in v))
w("")

std_actions = {d["id"] for p, d in std if isinstance(d, dict) and d.get("schema") == "spatial.action"}
std_inter = {d["id"] for p, d in std if isinstance(d, dict) and d.get("schema") == "spatial.interaction"}
std_typ = {d["id"]: p for p, d in std if isinstance(d, dict) and d.get("schema") == "spatial.typology"}
all_action_ids = {k for k, v in defs.items() if any(s == "spatial.action" for s, _ in v)}
all_inter_ids = {k for k, v in defs.items() if any(s == "spatial.interaction" for s, _ in v)}

w("## Mutation discriminator and step operation checks (std interactions/actions)")
bad_effects = []; bad_steps = []
for p, d in std:
    if not isinstance(d, dict): continue
    if d.get("schema") == "spatial.interaction":
        def walk(x, path):
            if isinstance(x, dict):
                if "effects" in x and isinstance(x["effects"], list):
                    for i, e in enumerate(x["effects"]):
                        if not (isinstance(e, dict) and "mutation" in e):
                            bad_effects.append((p, path, i, list(e.keys()) if isinstance(e, dict) else type(e).__name__))
                for k, v in x.items(): walk(v, path + "." + k)
            elif isinstance(x, list):
                for i, v in enumerate(x): walk(v, f"{path}[{i}]")
        walk(d, "")
    if d.get("schema") == "spatial.action":
        for i, s in enumerate(d.get("steps", [])):
            if not (isinstance(s, dict) and "operation" in s):
                bad_steps.append((p, i, list(s.keys()) if isinstance(s, dict) else type(s).__name__))
w(f"interaction effects missing mutation: {len(bad_effects)}")
for b in bad_effects[:50]: w(f"  {os.path.relpath(b[0], PLUGIN)} {b[1]}[{b[2]}] keys={b[3]}")
w(f"action steps missing operation: {len(bad_steps)}")
for b in bad_steps[:50]: w(f"  {os.path.relpath(b[0], PLUGIN)} step {b[1]} keys={b[2]}")
w("")

w("## Legacy keys check (type/op/kind on effects or steps)")
legacy = []
for p, d in std:
    if not isinstance(d, dict): continue
    def walk2(x):
        if isinstance(x, dict):
            for k in ("type", "op", "effect", "step"):
                if k in x and isinstance(x.get(k), str) and ("effects" in str(x.keys()) or "steps" in str(x.keys())):
                    legacy.append((p, k))
            for v in x.values(): walk2(v)
        elif isinstance(x, list):
            for v in x: walk2(v)
    walk2(d)
w(f"effect/step objects using type/op/effect/step keys: {len(legacy)}")
for b in legacy[:20]: w(f"  {os.path.relpath(b[0], PLUGIN)} key={b[1]}")
w("")

w("## Reference resolution (plugin-wide)")
dang = []
refcount = collections.Counter()
for p, d in std:
    if not isinstance(d, dict): continue
    def walk3(x):
        if isinstance(x, dict):
            m = x.get("mutation")
            if m == "action" and isinstance(x.get("action"), str):
                refcount["action"] += 1
                if x["action"] not in all_action_ids: dang.append((p, "action", x["action"]))
            if m == "interaction.call" and isinstance(x.get("interaction"), str):
                refcount["interaction.call"] += 1
                if x["interaction"] not in all_inter_ids: dang.append((p, "interaction.call", x["interaction"]))
            for v in x.values(): walk3(v)
        elif isinstance(x, list):
            for v in x: walk3(v)
    walk3(d)
    if d.get("schema") == "spatial.typology":
        for a in d.get("actions", []):
            refcount["typology->action"] += 1
            if a not in all_action_ids: dang.append((p, "typology.actions", a))
        for a in d.get("interactions", []):
            refcount["typology->interaction"] += 1
            if a not in all_inter_ids: dang.append((p, "typology.interactions", a))
w(f"reference counts: {dict(refcount)}")
w(f"dangling references (plugin-wide id lookup): {len(dang)}")
for p, kind, tgt in dang: w(f"  {os.path.relpath(p, PLUGIN)} [{kind}] -> {tgt}")
w("")

w("## Typologies with no constructing action/interaction")
constructed = collections.defaultdict(set)
for p, d in std:
    if isinstance(d, dict) and d.get("schema") == "spatial.typology":
        for a in d.get("actions", []): constructed[d["id"]].add(("action", a))
        for a in d.get("interactions", []): constructed[d["id"]].add(("interaction", a))
none = []
for tid, p in sorted(std_typ.items()):
    d = [x for pp, x in std if pp == p][0]
    if not d.get("actions") and not d.get("interactions"):
        none.append((tid, os.path.relpath(p, PLUGIN)))
w(f"typologies with empty actions AND interactions: {len(none)}")
for t in none: w(f"  {t[0]} @ {t[1]}")
# also: actions/interactions in standards that are not referenced by any typology
ref_act = set(); ref_int = set()
for tid in std_typ:
    d = [x for pp, x in std if pp == std_typ[tid]][0]
    ref_act |= set(d.get("actions", [])); ref_int |= set(d.get("interactions", []))
orph_a = sorted(std_actions - ref_act); orph_i = sorted(std_inter - ref_int)
w(f"standards actions not listed by any typology: {len(orph_a)}")
for a in orph_a: w(f"  {a}")
w(f"standards interactions not listed by any typology: {len(orph_i)}")
for a in orph_i: w(f"  {a}")
w("")

w("## Typology actions/interactions with no matching definition")
tmis = []
for tid in std_typ:
    d = [x for pp, x in std if pp == std_typ[tid]][0]
    for a in d.get("actions", []):
        if a not in std_actions: tmis.append((tid, "action", a))
    for a in d.get("interactions", []):
        if a not in std_inter: tmis.append((tid, "interaction", a))
w(f"count: {len(tmis)}")
for t in tmis: w(f"  {t}")
w("")

w("## Transformations")
tr = [(p, d) for p, d in std if isinstance(d, dict) and d.get("schema") == "spatial.transformation"]
trids = collections.Counter(d["id"] for p, d in tr)
w(f"transformation files: {len(tr)}, unique ids: {len(trids)}")
for k, v in trids.items():
    if v > 1: w(f"  duplicate id {k} x{v}")
w("")
open(sys.argv[2], "w", encoding="utf-8").write("\n".join(out) + "\n")
print("ok", len(out))
