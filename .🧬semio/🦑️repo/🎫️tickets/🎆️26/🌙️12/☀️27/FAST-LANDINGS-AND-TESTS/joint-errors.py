#!/usr/bin/env python3
"""⚖️ Sorts the errors of a joint type check by stage. Usage: joint-errors.py <log> <sums.json> [<earlier log>...]: per stage its own errors, then the importing files with errors, each with the stages it imports by relative path and how many of its errors an earlier log names word for word."""
import collections,json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");P=r"^([^\s:(][^:(]*?\.(?:ts|tsx|mts))\((\d+),(\d+)\): error (TS\d+): (.*)$"
rd=lambda n:[(f,l,c,re.sub(r'import\("[^"]*"\)','import()',m)) for f,l,_,c,m in re.findall(P,open(n,encoding="utf8",errors="replace").read(),re.M)]
s=json.load(open(sys.argv[2]));s=list(s.get("stages",s));own=collections.defaultdict(list)
for n in s:
    for p in json.load(open(S+n+"/stage.json"))["bases"]:own[p].append(n)
E=rd(sys.argv[1]);old=collections.Counter(e for n in sys.argv[3:] for e in set(rd(n)));mine=collections.defaultdict(list);rest=collections.defaultdict(list)
for e in E:
    if e[0] in own:
        for n in own[e[0]]:mine[n].append(e)
    else:rest[e[0]].append(e)
print(len(E),"errors listed,",sum(map(len,rest.values())),"in",len(rest),"importing files")
for n in s:
    print(len(mine[n]),n)
    for f,l,c,m in mine[n][:12]:print("     ",f[-90:],l,c,m[:150])
rel=re.compile(r'["\'](\.{1,2}/[^"\'\n]+)["\']')
for f,a in sorted(rest.items()):
    x=open(L+f,encoding="utf8",errors="ignore").read();hit=sorted({n[:24] for r in rel.findall(x) for n in own.get(os.path.normpath(os.path.join(os.path.dirname(f),r)),[])})
    print(" ",len(a),"known",sum(old[e]>0 for e in a),f[-75:],"|",",".join(hit) or "-")
