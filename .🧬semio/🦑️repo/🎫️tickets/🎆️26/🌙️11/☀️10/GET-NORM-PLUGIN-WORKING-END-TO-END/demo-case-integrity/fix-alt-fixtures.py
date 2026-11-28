import copy, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from fixture_lib import *
SUFFIX = re.compile(r"(-alt|-changed|-2)$")
CATALOGUE = {"entryId", "function_id"} | ({"materialId", "newMaterialId"} if "din4108" in sys.argv[1] else set())
apply = len(sys.argv) > 2 and sys.argv[2] == "apply"
left = []; fixed = 0
for case in cases(sys.argv[1]):
    todo = [(k, v) for k, v in dangling(case, skip=CATALOGUE)]
    if not todo: continue
    before, after = load(case, "before"), load(case, "after")
    ok = True
    for key, value in todo:
        base = SUFFIX.sub("", value)
        if base != value and arrays_holding(before, base):
            if apply:
                clone_into(before, base, value); clone_into(after, base, value)
        else:
            ok = False
            left.append((os.path.basename(os.path.dirname(case)), key, value))
    if apply and any(True for _ in todo):
        save(case, "before", before); save(case, "after", after)
    fixed += ok
print(sys.argv[1], "auto", fixed, "left", len(left))
for item in left: print("   ", item)
