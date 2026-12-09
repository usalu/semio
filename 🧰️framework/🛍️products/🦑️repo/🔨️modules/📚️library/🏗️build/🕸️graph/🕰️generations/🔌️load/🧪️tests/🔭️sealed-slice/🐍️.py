import json,os,sys
root=sys.argv[1];start=sys.argv[2]
names={}
for owner in sorted(os.listdir(os.path.join(root,"pkg"))):
    with open(os.path.join(root,"pkg",owner,"src","index.ts"),encoding="utf8") as handle:
        names[owner]=[line.split("@syn/")[1].split('"')[0] for line in handle if "@syn/" in line]
seen=set();pending=[start]
while pending:
    name=pending.pop()
    if name in seen:
        continue
    seen.add(name);pending.extend(names[name])
print(json.dumps(sorted(seen)))
