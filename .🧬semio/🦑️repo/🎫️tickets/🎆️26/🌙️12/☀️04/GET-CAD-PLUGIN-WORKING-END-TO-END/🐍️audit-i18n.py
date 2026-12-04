import os, sys, json, collections
P = sys.argv[1]
out = []
w = out.append
missing_de = []; missing_en = []; plain = collections.Counter(); plain_ex = {}
loc_keys = collections.Counter()
for dp, dn, fn in os.walk(P):
    dn[:] = [d for d in dn if d != "node_modules"]
    for f in fn:
        if not f.endswith(".json"): continue
        p = os.path.join(dp, f)
        try: d = json.load(open(p, encoding="utf-8"))
        except: continue
        rel = os.path.relpath(p, P)
        def walk(x, path):
            if isinstance(x, dict):
                ks = set(x.keys())
                if ks and ks <= {"en", "de"} and "en" in ks:
                    if "de" not in ks: missing_de.append((rel, path))
                    loc_keys["en/de-object"] += 1
                if "native" in x or "reuse" in x:
                    for slot in ("native", "reuse"):
                        if slot in x and isinstance(x[slot], dict):
                            s = x[slot]
                            if "en" not in s: missing_en.append((rel, path + "." + slot, "no en"))
                            if "de" not in s: missing_de.append((rel, path + "." + slot, "no de"))
                        elif slot in x and isinstance(x[slot], str):
                            plain[slot] += 1; plain_ex.setdefault(slot, (rel, path))
                for k, v in x.items():
                    if k in ("label", "title", "description", "placeholder", "tooltip", "message", "text") and isinstance(v, str):
                        plain[k] += 1; plain_ex.setdefault(k, (rel, path + "." + k))
                    walk(v, path + "." + k)
            elif isinstance(x, list):
                for i, v in enumerate(x): walk(v, f"{path}[{i}]")
        walk(d, "")
w("## Localized {en,de} objects")
w(f"localized en-objects counted: {loc_keys}")
w(f"missing German entries (de absent in en/de-localized object): {len(missing_de)}")
for m in missing_de[:80]: w(f"  {m}")
w(f"missing English entries: {len(missing_en)}")
for m in missing_en[:40]: w(f"  {m}")
w("")
w("## Plain-string user-facing fields (not in localized structure)")
for k, v in plain.most_common(): w(f"  {k}: {v} e.g. {plain_ex[k]}")
open(sys.argv[2], "w", encoding="utf-8").write("\n".join(out) + "\n")
print("ok")
