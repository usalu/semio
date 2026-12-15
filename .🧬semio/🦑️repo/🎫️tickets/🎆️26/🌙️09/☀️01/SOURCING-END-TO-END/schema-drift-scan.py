import json, os, sys, collections
R = "/Users/ueli/Documents/semio"
L = R + "/.cache/f/lost"
ROOTS = ("🧰️framework", "✏️s", "🌎️hub")
NAME = "🔣️.json"
NUM = ("minimum", "maximum", "minLength", "maxLength", "minItems", "maxItems", "minProperties", "maxProperties", "exclusiveMinimum", "exclusiveMaximum")

def load(p):
    try:
        with open(p, encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return None

def items(n, path=""):
    out = {}
    if isinstance(n, dict):
        for k, v in n.items():
            if k == "properties" and isinstance(v, dict):
                for pk, pv in v.items():
                    out[("prop", f"{path}/properties/{pk}")] = pv
                    out.update(items(pv, f"{path}/properties/{pk}"))
                continue
            if k in ("definitions", "$defs") and isinstance(v, dict):
                for dk, dv in v.items():
                    out[("def", f"{path}/{k}/{dk}")] = dv
                    out.update(items(dv, f"{path}/{k}/{dk}"))
                continue
            if k == "enum" and isinstance(v, list):
                for e in v:
                    out[("enum", f"{path}/enum", json.dumps(e, sort_keys=True))] = e
                continue
            if k == "required" and isinstance(v, list):
                for e in v:
                    if isinstance(e, str):
                        out[("required", f"{path}/required", e)] = e
                continue
            if k in NUM and isinstance(v, (int, float)):
                out[("num", f"{path}/{k}")] = v
                continue
            out.update(items(v, f"{path}/{k}"))
    elif isinstance(n, list):
        for i, v in enumerate(n):
            out.update(items(v, f"{path}/{i}"))
    return out

def loosened(k, lost, live):
    key = k[1].rsplit("/", 1)[1]
    if key in ("minimum", "minLength", "minItems", "minProperties", "exclusiveMinimum"):
        return lost < live
    return lost > live

res = collections.OrderedDict()
for h in sorted(os.listdir(L)):
    for root in ROOTS:
        base = os.path.join(L, h, root)
        if not os.path.isdir(base):
            continue
        for dp, dn, fn in os.walk(base):
            if NAME not in fn:
                continue
            lp = os.path.join(dp, NAME)
            rel = os.path.relpath(lp, os.path.join(L, h))
            live = os.path.join(R, rel)
            if not os.path.isfile(live):
                res.setdefault(rel, {"live_missing": True, "copies": []})
                continue
            ld, lv = load(lp), load(live)
            if ld is None or lv is None:
                continue
            li, vi = items(ld), items(lv)
            miss = []
            for k, v in li.items():
                if k not in vi:
                    miss.append({"kind": k[0], "at": k[1], "id": k[2] if len(k) > 2 else None, "lostValue": v if k[0] in ("num", "enum", "required") else "<subschema>"})
                elif k[0] == "num" and loosened(k, v, vi[k]):
                    miss.append({"kind": "loosened", "at": k[1], "lostValue": v, "liveValue": vi[k]})
            if miss:
                e = res.setdefault(rel, {"copies": []})
                e["copies"].append({"hlc": h, "missing": miss})
print(json.dumps(res, ensure_ascii=False, indent=1))
