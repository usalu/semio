import json,os,re
exec(open('/private/tmp/claude-501/s/246139639898/scratchpad/pb/v.py').read())
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/"
LIST=json.load(open(R+T+"🧾️edits/fonts-phase-b.json",encoding="utf-8"))
LIST["edits"]=[e for e in LIST["edits"] if not e["id"].startswith("p")]
P=D+"/🏅️standards/🔖️1/🪆️subsets/"; A=P+"✳️any/"
state={}
def cur(f):
    if f not in state: state[f]=text(f)
    return state[f]
for e in LIST["edits"]:
    s=cur(e["file"]); assert s.count(e["find"])==1,e["id"]; state[e["file"]]=s.replace(e["find"],e["replace"])
def emit(f,find,replace,note):
    s=cur(f); assert s.count(find)==1,(f.split("subsets/")[-1],find[:80],s.count(find))
    state[f]=s.replace(find,replace); e={"id":"p"+str(len(LIST["edits"])),"file":f,"find":find,"replace":replace}
    if note:e["note"]=note
    LIST["edits"].append(e)
def sub(f,old,new,note=None,times=1):
    """replaces each of `times` occurrences of old, widening each find until it is unique"""
    s=cur(f); assert s.count(old)==times,(f.split("subsets/")[-1],old[:90],s.count(old),times)
    at=0
    for _ in range(times):
        s=cur(f); i=s.index(old,at); j=i; k=i+len(old)
        while s.count(s[j:k])!=1:
            j=max(0,j-12)
            if j==0: k=min(len(s),k+12)
        emit(f,s[j:k],s[j:i]+new+s[i+len(old):k],note); at=i+len(new)
def done():
    json.dump(LIST,open(R+T+"🧾️edits/fonts-phase-b.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
    print(len(LIST["edits"]),"edits")
