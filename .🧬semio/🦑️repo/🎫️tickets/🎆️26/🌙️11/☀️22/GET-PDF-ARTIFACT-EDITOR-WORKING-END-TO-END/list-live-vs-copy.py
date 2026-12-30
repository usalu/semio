import os,sys,filecmp
"""🔍️ Lists the live files that differ from a captured source copy: changed or deleted captured files, and newer live files the copy lacks."""
live="/Users/ueli/Documents/semio"
copy=sys.argv[1]
stamp=os.stat(os.path.join(copy,".snapshot.json")).st_mtime-900
changed,deleted=[],[]
for d,ds,ns in os.walk(copy):
    for n in ns:
        c=os.path.join(d,n);r=os.path.relpath(c,copy)
        if r.startswith(".snapshot") or os.path.islink(c):continue
        l=os.path.join(live,r)
        if not os.path.isfile(l):deleted.append(r)
        elif os.path.getsize(l)!=os.path.getsize(c) or (os.stat(l).st_mtime>stamp and not filecmp.cmp(l,c,shallow=False)):changed.append(r)
added=[]
skip={".git","node_modules","target","🗑️generated",".cache","dist"}
for d,ds,ns in os.walk(live):
    ds[:]=[x for x in ds if x not in skip and not x.startswith(".cache")]
    for n in ns:
        l=os.path.join(d,n);r=os.path.relpath(l,live)
        try:s=os.lstat(l)
        except OSError:continue
        if max(s.st_mtime,s.st_ctime)>stamp and not os.path.lexists(os.path.join(copy,r)):added.append(r)
for k,v in (("changed",changed),("deleted",deleted),("added",added)):
    print(k,len(v))
    for r in sorted(v):print("  ",r)
