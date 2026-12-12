import json,sys
d=json.load(sys.stdin);base=d["base"]
names=sorted(n for n in d["lanes"] if not n.startswith(".") and not n.endswith(".lock") and n not in d["files"] and n!=d["current"])
roots=[base+"/"+n for n in names]+[d["liveRoot"]]
lane=base+"/"+d["current"]
def rebase(text):
    for r in sorted(roots,key=len,reverse=True):
        if text==r or text.startswith(r+"/"): return lane+text[len(r):]
    return text
print(json.dumps({"roots":roots,"rebased":[rebase(t.replace("{lane}",roots[0]).replace("{other}",roots[1])) for t in d["texts"]]}))
