import re,os,subprocess
O="/Users/ueli/.l/3f08/st-agent-581eb8/"; P="✏️s/🔌️plugins/📐️cad/🧩️extensions/"
W={"hub":"🌎️hub","structure":P+"🏛️aec-building-structure","building":P+"🏢️aec-building","shape":P+"📐️spatial-shape","energy":P+"🔥️aec-building-energy","root":"."}
def read(w):
    r={}
    for b in open(O+w+"/Cargo.lock",encoding="utf8").read().split("[[package]]")[1:]:
        g=lambda k:(re.search(r'^%s = "(.*)"'%k,b,re.M) or [None,None])[1]
        if g("source"): r.setdefault(g("name"),set()).add(g("version"))
    return r
L={k:read(w) for k,w in W.items()}
for k in L: print(k,len(L[k]))
s=L["structure"]
for k in ("building","shape","energy"): print("structure vs",k,{n:(s[n],L[k][n]) for n in set(s)&set(L[k]) if s[n]!=L[k][n]})
print("hub vs extension")
d=[n for n in sorted(set(s)&set(L["hub"])) if s[n]!=L["hub"][n]]
for n in d: print("  ",n,"hub",sorted(L["hub"][n]),"ext",sorted(s[n]),"root",sorted(L["root"].get(n,[])))
print(len(d))
locks=[l for l in open("/private/tmp/claude-501/s/956004575037/scratchpad/places.txt").read().split("\n") if l]
import collections
v=collections.Counter()
for l in locks:
    p=O+os.path.dirname(l)
    if os.path.exists(p+"/Cargo.lock"):
        x=read(os.path.dirname(l)); v[("syn",tuple(sorted(x.get("syn",()))))]+=1
print(v.most_common(8))
