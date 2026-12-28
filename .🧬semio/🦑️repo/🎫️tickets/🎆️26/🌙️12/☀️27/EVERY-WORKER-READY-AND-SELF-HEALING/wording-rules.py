"""🔢️ Measures candidate summary rules on the real automatic reports: how many blockers remain and which different faults a rule would merge."""
import json,re,collections,os
H=os.path.dirname(os.path.abspath(__file__)); R=json.load(open(f"{H}/🗑️generated/open.json")); R=R.get("blockers",R)
KEEP=r"(?i:exit(?: status| code)?|status|code|signal|HTTP|version|port|errno|TS|error)"
RULES=[(r'^\{.*?"notice":\{"en":"((?:[^"\\]|\\.)*)".*$',r"\1"),
 (r"\bu/l/q[0-9a-f]+/","<build>/"),
 (r"\b(pid|runs)=\d+",r"\1=<n>"),
 (r"(?<![\w.:/@#<=-])(?<!exit )(?<!status )(?<!code )(?<!signal )(?<!HTTP )(?<!version )(?<!port )(?<!answered )\d+(?:[.,]\d+)*(?:/\d+(?:[.,]\d+)*)?(?=$|[\s,;)]|s\b|x\b)","<n>")]
def norm(s):
    for p,t in RULES: s=re.sub(p,t,s)
    return re.sub(r"\s+"," ",s).strip()
A=[r for r in R if r["reporters"]==["fleet-readiness"]]; before=collections.Counter(r["summary"] for r in A); g=collections.defaultdict(set)
for r in A: g[norm(r["summary"])].add(r["summary"])
print(len(A),"reports,",len(before),"wordings before,",len(g),"after")
for k,v in sorted(g.items(),key=lambda x:-len(x[1])):
    if len(v)>1: print(len(v),k[:210])
print("--- changed singles"); [print("  ",k[:170]) for k,v in g.items() if len(v)==1 and next(iter(v))!=k]
