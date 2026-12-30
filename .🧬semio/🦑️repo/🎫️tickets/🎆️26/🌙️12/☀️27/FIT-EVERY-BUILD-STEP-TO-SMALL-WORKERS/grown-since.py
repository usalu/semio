"""📈 What grew on this disk since a time: the allocated bytes of the files created or replaced after it, per folder. Reads names and facts only. Clones count in full, a hard link once. python3 -I grown-since.py <HH:MM> <depth> <folder>..."""
LIMIT=900
import collections,datetime,os,sys,time
at=datetime.datetime.combine(datetime.date.today(),datetime.time.fromisoformat(sys.argv[1])).timestamp();depth=int(sys.argv[2]);began=time.time()
for top in sys.argv[3:]:
    top=os.path.expanduser(top);total=collections.Counter();count=collections.Counter();seen=set();stack=[top];n=0;dev=os.lstat(top).st_dev if os.path.exists(top) else None
    if dev is None:print("absent",top);continue
    start=time.time();cut=False
    while stack:
        if time.time()-start>LIMIT:cut=True;break
        d=stack.pop()
        try:rows=list(os.scandir(d))
        except OSError:continue
        for r in rows:
            try:s=r.stat(follow_symlinks=False)
            except OSError:continue
            n+=1
            if r.is_dir(follow_symlinks=False):
                if s.st_dev==dev:stack.append(r.path)
                continue
            if s.st_ctime<at or (s.st_dev,s.st_ino) in seen:continue
            if s.st_nlink>1:seen.add((s.st_dev,s.st_ino))
            k="/".join(os.path.relpath(r.path,top).split("/")[:depth]);total[k]+=s.st_blocks*512;count[k]+=1
    print(f"== {top}: {sum(total.values())/2**30:.2f} GiB new since {sys.argv[1]}, {n} entries read, {time.time()-start:.0f} s"+(" CUT at the limit, a lower bound" if cut else ""),flush=True)
    for k,v in total.most_common(9):
        if v>50*2**20:print(f"   {v/2**30:6.2f} GiB {count[k]:7d} files  {k}",flush=True)
