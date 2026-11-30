"""H278: the three small table edits that follow from the new `claim` operation, applied to staged copies: the operation-name enum of the catalogue schema, the note count of the scoping fixture (every note of the staged catalogue is rendered) and the `none` row of the requires fixture, rewritten from the staged catalogue (it also adds `land` and `limits`, which the live fixture lacks). usage: python3 edit-misc.py <catalog.json> <schema.json> <scoping.json> <requires.json>"""
import json,re,sys
catalog,schema,scoping,requires=sys.argv[1:5]
c=json.load(open(catalog,encoding="utf8"))
s=open(schema,encoding="utf8").read()
assert '"session"]' in s and '"claim"' not in s
open(schema,"w",encoding="utf8").write(s.replace('"service", "session"]','"service", "session", "claim"]',1))
t=open(scoping,encoding="utf8").read()
old=int(re.search(r'"noteCount": (\d+)',t).group(1))
open(scoping,"w",encoding="utf8").write(t.replace('"noteCount": %d'%old,'"noteCount": %d'%(old+2),1))
r=open(requires,encoding="utf8").read()
names=[o["name"] for o in c["operations"] if o.get("requires")=="none"]
line=re.search(r'    "none": \[[^\]]*\]',r)
assert line
open(requires,"w",encoding="utf8").write(r.replace(line.group(0),'    "none": ['+", ".join(json.dumps(n) for n in names)+"]",1))
print("none",len(names),"noteCount",old,"->",old+2)
