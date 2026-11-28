import copy, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from fixture_lib import *
family = sys.argv[1]; apply = len(sys.argv) > 2 and sys.argv[2] == "apply"
SKIP = {"entryId", "function_id"}
ALL = cases(family)
def stem(key):
    s = re.sub(r"^new", "", key)
    s = re.sub(r"(_id|Id)$", "", s)
    s = s.lower().replace("_", "")
    for word in ("maxcase", "mincase", "loadcase"):
        if s == word: return "case" if word != "loadcase" else "loadcase"
    if s.endswith("material"): return "material"
    if s.endswith("section"): return "section"
    if s.endswith("member"): return "member"
    return s
def candidates(doc, st):
    return [k for k, v in doc.items() if isinstance(v, list) and (st in k.lower().replace("_", "") ) and k.lower() != "cases" or isinstance(v, list) and st == "case" and "case" in k.lower() and k != "cases"]
def template(st, doc):
    for k in candidates(doc, st):
        if doc[k]: return k, copy.deepcopy(doc[k][0])
    for other in ALL:
        o = load(other, "before")
        for k in candidates(o, st):
            if o[k]: return k, copy.deepcopy(o[k][0])
    return None, None
left = 0
for case in ALL:
    todo = dangling(case, skip=SKIP)
    if not todo: continue
    before, after = load(case, "before"), load(case, "after")
    for key, value in todo:
        st = stem(key)
        coll, row = template(st, before)
        if coll is None:
            print("NO TEMPLATE", family, os.path.basename(os.path.dirname(case)), key, value, st); left += 1; continue
        row["id"] = value
        for doc in (before, after):
            doc.setdefault(coll, [])
            if all(r.get("id") != value for r in doc[coll]): doc[coll].append(copy.deepcopy(row))
        print("ADD", os.path.basename(os.path.dirname(case)), coll, value)
    if apply:
        save(case, "before", before); save(case, "after", after)
print(family, "unresolved", left)
