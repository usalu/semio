"""🧾️ Compares two full listings of g1-m22 (08:58 and now) with the hub's copy: every file new or changed since the morning, or unsent by the morning's sorting, must lie in the copy with its size and time, or equal live or a journal by size and arrival. Names the rest; files above 1 MiB apart. Reads local files only. Usage: python3 -I m22-fresh.py"""
import collections,glob,json,os,sqlite3,time
L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";A=json.load(open(L+"m22-full-0858.json"))["files"];N=json.load(open(L+"m22-full.json"))["files"];d=sqlite3.connect(f"file:{L}m22-unsent.sqlite?mode=ro",uri=True,timeout=60);D={p:(b,int(t),s) for p,b,t,s in d.execute("select path,bytes,mtime_ms,sha256 from files")}
moved={p:v for p,v in N.items() if A.get(p,[None])[:2]!=v[:2]};J=collections.defaultdict(set)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in moved or p in D:
            j=l.find('"bytes":');k=l.find('"sha256":"');J[p].add((int(l[j+8:].split(",")[0].split("}")[0]) if j>=0 else -1,l[k+10:k+74] if k>=0 else None))
unsent={p for p,(b,t,s) in D.items() if not any(x[1]==s for x in J[p]) and p in N};rest=collections.defaultdict(list)
for p,v in moved.items():
    z,t=v[0],int(v[1])
    if p in D and D[p][:2]==(z,t):continue
    if any(x[0]==z for x in J[p]):rest["arrived by size (a journal has a version of this size)"].append((z,t,p));continue
    rest["above 1 MiB, not in the copy" if z>1<<20 else "NOT IN THE COPY"].append((z,t,p))
big=[(v[0],int(v[1]),p) for p,v in N.items() if v[0]>1<<20 and not any(x[0]==v[0] for x in J[p]) and not (os.path.isfile(R+p) and os.path.getsize(R+p)==v[0])]
print(time.strftime("%T"),len(N),"files on m22 |",len(moved),"new or changed since 08:58 |",len(set(A)-set(N)),"gone since | texts in the copy that no journal has and m22 still names:",len(unsent),"| of them with the copy's size and time:",sum(D[p][:2]==(N[p][0],int(N[p][1])) for p in unsent))
for k,v in rest.items():
    print(len(v),k)
    if not k.startswith("arrived"):[print("  ",z,time.strftime("%d %H:%M",time.localtime(t/1000)),p) for z,t,p in sorted(v,key=lambda x:-x[1])[:40]]
print(len(big),"files above 1 MiB on m22 whose size neither live nor a journal knows:");[print("  ",round(z/1048576,1),"MB",time.strftime("%d %H:%M",time.localtime(t/1000)),p) for z,t,p in sorted(big,reverse=True)[:60]]
