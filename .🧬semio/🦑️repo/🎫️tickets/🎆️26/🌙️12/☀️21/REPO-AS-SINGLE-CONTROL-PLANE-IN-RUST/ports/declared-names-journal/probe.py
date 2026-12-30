import os,time,sys,collections
from concurrent.futures import ThreadPoolExecutor
from multiprocessing.pool import ThreadPool
rows=[l.rstrip('\n').split('\t',4) for l in open('.cache/declared-names/names.tsv',encoding='utf-8').read().split('\n')[1:] if l]
dirs=[r[4] for r in rows if r[0]=='d']; files=[r[4] for r in rows if r[0]=='f']
depth=[p.count('/')+1 for p in dirs]
kids=collections.defaultdict(list)
for p in dirs:
    if p: kids[p.rpartition('/')[0]].append(p.rpartition('/')[2])
print("dirs",len(dirs),"files",len(files),"leaf",len(dirs)-len(kids),"parents",len(kids),"mean depth",sum(depth)/len(depth),"mean path bytes",sum(len(p.encode()) for p in dirs)/len(dirs))
def full(chunk):
    for p in chunk:
        try: os.lstat(p or '.')
        except OSError: pass
def rel(items):
    for parent,names in items:
        fd=os.open(parent or '.',os.O_RDONLY)
        for n in names: os.stat(n,dir_fd=fd,follow_symlinks=False)
        os.close(fd)
def scan(items):
    for parent,names in items:
        with os.scandir(parent or '.') as it:
            for e in it:
                if e.is_dir(follow_symlinks=False): e.stat(follow_symlinks=False)
def timed(label,fn,items,n=1):
    c=time.process_time(); w=time.time(); u=os.times()
    chunks=[items[i::64] for i in range(64)]
    if n==1: fn(items)
    else:
        with ThreadPool(n) as pool: pool.map(fn,chunks)
    v=os.times()
    print(f"{label:28} wall {1000*(time.time()-w):6.0f} ms  user {1000*(v.user-u.user):6.0f}  sys {1000*(v.system-u.system):6.0f}")
full(dirs)
P=list(kids.items())
for _ in range(2):
    timed("lstat full path",full,dirs)
    timed("fstatat beside open parent",rel,P)
    timed("scandir parent + stat",scan,P)
