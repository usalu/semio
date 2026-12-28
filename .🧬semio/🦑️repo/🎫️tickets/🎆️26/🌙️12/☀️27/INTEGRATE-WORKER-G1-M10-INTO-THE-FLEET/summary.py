"""🧮️ Prints the classes of a classify.ts result with counts, sizes, heads and areas."""
import json,collections,sys
R=[json.loads(l) for l in open(sys.argv[1])]
for k in sorted({r["class"] for r in R}):
    X=[r for r in R if r["class"]==k]; print("==",k,len(X),round(sum(r["size"] for r in X)/1e6,1),"MB","locks",sum(r["path"].endswith(".lock") for r in X),collections.Counter(r["origin"] for r in X).most_common(5))
    for a,n in collections.Counter("/".join(r["path"].split("/")[:5])[:150] for r in X).most_common(8): print("    ",n,a)
    if len(X)<12:
        for r in X: print("      ",r["path"],*[(r[c] or "-")[:8] for c in ("base","local","head")])
