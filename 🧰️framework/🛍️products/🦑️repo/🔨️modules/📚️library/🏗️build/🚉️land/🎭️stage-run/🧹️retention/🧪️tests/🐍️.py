import json,re,sys

SUFFIXES=[".real",".lock",".sync.json"]
BODY=re.compile(r"^st-[A-Za-z0-9._-]+-[0-9a-f]{6}$")

def parts(name):
    head,form=name,None
    match=re.fullmatch(r"(.*?)(\.sync\.json\.[0-9]+)",name)
    if match:
        head,form=match.group(1),match.group(2)
    else:
        for suffix in SUFFIXES:
            if name.endswith(suffix):
                head,form=name[:-len(suffix)],suffix
                break
    if not BODY.match(head):
        return None,None
    return head,form

def holder(name,lock,overlay,removing):
    stem,form=parts(name)
    if stem is None:
        return None
    if lock=="held":
        return "lock:"+stem
    if lock=="unknown":
        return "lock:unprobeable"
    if removing and form is not None and form!=".real" and overlay:
        return "overlay:"+stem
    return None

corpus=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps({
    "parts":[dict(zip(("stem","form"),parts(row["name"]))) for row in corpus["parts"]],
    "holders":[holder(row["name"],row["lock"],row["overlay"],row["removing"]) for row in corpus["holders"]],
}))
