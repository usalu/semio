import json,sys

policy=json.load(open(sys.argv[1],encoding="utf8"))
fixture=json.load(sys.stdin)
exact={}
prefixes=[]
for row in policy["classes"]:
    for match in row["match"]:
        if match["kind"]=="exact":exact[match["value"]]=row
        else:prefixes.append((match["value"],row))
prefixes.sort(key=lambda entry:-len(entry[0]))

def classify(resource):
    if resource in exact:return exact[resource]
    for value,row in prefixes:
        if resource.startswith(value):return row
    raise SystemExit("unclassified "+resource)

def allowed(held,wanted,request):
    for edge in policy["allowed"]:
        if edge["from"]!=classify(held[0])["id"] or edge["to"]!=wanted["id"]:continue
        binding=edge.get("binding")
        if binding is None:return True
        if binding["kind"]=="held-prefix" and held[0].startswith(binding["fromPrefix"]):return True
        if binding["kind"]=="held-shared-segment" and held[1]=="shared" and held[0].startswith(binding["fromPrefix"]) and binding["segment"] in held[0]:return True
    return False

def replay(steps):
    held=[]
    found=[]
    for step in steps:
        if step["op"]=="release":
            held=[row for row in held if row[0]!=step["resource"]]
            continue
        wanted=classify(step["resource"])
        if wanted["rank"]>0 and not wanted.get("inert"):
            later=[row for row in held if classify(row[0])["rank"]>wanted["rank"] and not classify(row[0]).get("inert") and not allowed(row,wanted,step)]
            if later:found.append(step["resource"])
        held.append((step["resource"],step["mode"]))
    return found

print(json.dumps({row["id"]:replay(row["steps"]) for row in fixture["sequences"]}))
