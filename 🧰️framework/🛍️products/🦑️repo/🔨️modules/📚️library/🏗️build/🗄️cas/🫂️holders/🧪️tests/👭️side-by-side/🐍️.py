import json,os,re,sys

def entries(directory):
    found=[]
    for name in sorted(os.listdir(directory)):
        path=os.path.join(directory,name)
        if name.startswith("."):
            continue
        if os.path.isdir(path):
            found+=entries(path)
        elif name.endswith(".json"):
            found.append(path)
    return found

rows=[]
for path in entries(sys.argv[1]):
    try:
        value=json.load(open(path,encoding="utf8"))
    except ValueError:
        continue
    named=[output["sha256"] for output in value.get("outputs",[])]+[value.get("stdout")]
    rows.append([path,sorted({digest for digest in named if isinstance(digest,str) and re.fullmatch("[0-9a-f]{64}",digest)})])
json.dump(rows,sys.stdout)
