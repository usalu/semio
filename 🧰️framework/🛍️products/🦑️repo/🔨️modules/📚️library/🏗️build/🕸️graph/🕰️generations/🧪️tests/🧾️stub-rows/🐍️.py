import json,sys
KEEP=["root","kind","targets","nativeRoot","config","tag","reads"]
def stub(row):return {k:row[k] for k in KEEP if row.get(k)}
req=json.load(sys.stdin)
table=dict(req["initial"]);out=[]
for step in req["steps"]:
    for name in step["remove"]:table.pop(name,None)
    rebuilt=sorted(step["upsert"])
    table.update(step["upsert"])
    out.append({"stubs":{n:stub(r) for n,r in sorted(table.items())},"rebuilt":rebuilt})
print(json.dumps({"initial":{n:stub(r) for n,r in sorted(req["initial"].items())},"steps":out},sort_keys=True))
