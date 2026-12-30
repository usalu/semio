import json,sys,collections
a,b=[json.load(open(p,encoding="utf8")) for p in sys.argv[1:3]]
print("other top keys changed:",[k for k in set(a)|set(b) if k!="scopes" and a.get(k)!=b.get(k)])
A,B=a["scopes"],b["scopes"]; c=collections.Counter(); names=collections.defaultdict(list)
for k in sorted(set(A)|set(B)):
    if A.get(k)==B.get(k): continue
    kind="added" if k not in A else "removed" if k not in B else "changed"
    own="en1996" if "🪨️en1996" in (B.get(k) or A.get(k))["path"] else "/".join((B.get(k) or A.get(k))["path"].split("/")[:5])
    c[own,kind]+=1; names[own].append((kind,k))
for k,n in sorted(c.items()): print(n,k)
for o in names:
    print(o); [print("   ",*x) for x in names[o][:12]]
