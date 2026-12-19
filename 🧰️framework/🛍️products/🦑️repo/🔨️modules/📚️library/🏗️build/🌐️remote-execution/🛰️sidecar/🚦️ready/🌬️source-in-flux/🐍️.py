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
    if base!="" and path.startswith(base+"/"):
        rel=path[len(base)+1:]
    elif path.startswith("/") or re.match(r"^[A-Za-z]:/",path):
        return None
    else:
        rel=re.sub(r"^(?:\./)+","",path)
    if rel=="" or any(part in POLICY["ignoredSegments"] for part in rel.split("/")):
        return None
    return rel

def classify(lines,root,ages):
    pending=None
    def judge(code,file):
        rel=relative(file,root)
        if rel is None:
            return None
        age=ages.get(rel)
        return {"file":rel,"code":code,"ageMs":age} if age is not None and age<=POLICY["recentMilliseconds"] else None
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
                found=judge(pending,(match.group(rule["fileGroup"]) or "")+rule.get("fileSuffix",""))
                pending=None
                if found:
                    return found
            else:
                found=judge(code,(match.group(rule["fileGroup"]) or "")+rule.get("fileSuffix",""))
                if found:
                    return found
            break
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
    "classify":[classify(row["lines"],row["root"],row["ages"]) for row in VECTORS["classify"]],
    "settle":[settle(row.get("changedMs"),row["now"],row.get("waitingSinceMs")) for row in VECTORS["settle"]]
}))
