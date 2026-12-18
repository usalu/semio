import json,sys
d=json.load(open(sys.argv[1]))
for c in d["cases"]:
    got="drain" if c["running"]>0 and c["ageMs"]<=d["graceMs"] else "drop"
    assert got==c["expect"],c
print("ok",len(d["cases"]))
