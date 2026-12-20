"""🌬️ Independent model of source in flux: classifies evidence lines with Python `re` and decides the quiet-cut wait, over the vectors and the schema given as arguments.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def relative(path,root):
    path=path.replace("\\","/")
    base=re.sub(r"/+$","",root.replace("\\","/"))
    cut=re.match(POLICY["snapshotRoot"],path)
    if cut:
        rel=path[cut.end():]
    elif base!="" and path.startswith(base+"/"):
        rel=path[len(base)+1:]
    elif path.startswith("/") or re.match(r"^[A-Za-z]:/",path):
        return None
    else:
        rel=re.sub(r"^(?:\./)+","",path)
    if rel=="" or any(part in POLICY["ignoredSegments"] for part in rel.split("/")):
        return None
    return rel

def faults(lines,root):
    pending=None
    found=[]
    def add(code,file,replica):
        rel=relative(file,root)
        if rel is not None:
            found.append({"file":rel,"code":code,"replica":replica})
    for line in lines:
        line=re.sub(r"\x1b\[[0-9;]*m","",line)
        for rule in POLICY["rules"]:
            match=re.search(rule["pattern"],line)
            if match is None:
                continue
            code=rule.get("code") or match.group(rule.get("codeGroup",0))
            if rule["kind"]=="code":
                pending=code
            elif rule["kind"]=="file":
                if pending is None:
                    continue
                add(pending,(match.group(rule["fileGroup"]) or "")+rule.get("fileSuffix",""),False)
                pending=None
            else:
                add(code,(match.group(rule["fileGroup"]) or "")+rule.get("fileSuffix",""),bool(rule.get("replica")))
            break
    return found

def classify(lines,root,ages,tree_age):
    for fault in faults(lines,root):
        known=[]
        if fault["file"] in ages:
            known.append(ages[fault["file"]])
        if fault["replica"]:
            directory=fault["file"]
            while "/" in directory:
                directory=directory.rsplit("/",1)[0]
                if directory in ages:
                    known.append(ages[directory])
                    break
            if tree_age is not None:
                known.append(tree_age)
        if known and min(known)<=POLICY["recentMilliseconds"]:
            return {"file":fault["file"],"code":fault["code"],"ageMs":min(known)}
    return None

def settle(changed,now,since):
    if changed is None:
        return 0
    quiet=now-changed
    held=0 if since is None else now-since
    if quiet>=POLICY["settleMilliseconds"] or held>=POLICY["settleMaximumMilliseconds"]:
        return 0
    return max(1,min(POLICY["settleMilliseconds"]-quiet,POLICY["settleMaximumMilliseconds"]-held,POLICY["settlePollMilliseconds"]))

print(json.dumps({
    "faults":[faults(row["lines"],row["root"]) for row in VECTORS["faults"]],
    "classify":[classify(row["lines"],row["root"],row["ages"],row.get("treeAgeMs")) for row in VECTORS["classify"]],
    "settle":[settle(row.get("changedMs"),row["now"],row.get("waitingSinceMs")) for row in VECTORS["settle"]]
}))
