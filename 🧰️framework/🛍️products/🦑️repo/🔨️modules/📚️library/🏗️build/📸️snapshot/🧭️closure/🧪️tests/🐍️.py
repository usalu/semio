import json,posixpath,re,sys

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
policy=fixture["policy"]

def member(path):
    parts=path.split("/")
    if any(part in policy["excludedSegments"] for part in parts):
        return False
    if len(parts)==1:
        return True
    if parts[0] in policy["roots"]:
        return True
    return parts[0] in policy["rustRoots"] and (len(parts)==2 or parts[1] not in policy["heavyMembers"])

reference=fixture["references"]
files=reference["files"]
pattern=re.compile(r"[\"'`]((?:\.\./)+\.[A-Za-z][A-Za-z0-9_-]*/[^\"'`]+)[\"'`]")
missing=[]
for source,text in files.items():
    if not source.startswith("🧰️framework/") or "🧪️tests/" in source:
        continue
    for match in pattern.finditer(text):
        target=posixpath.normpath(posixpath.join(posixpath.dirname(source),match.group(1)))
        if not target.startswith("..") and target in files and not member(target):
            missing.append(source+" -> "+target)
print(json.dumps({"members":[member(case["path"]) for case in fixture["cases"]],"missing":missing}))
