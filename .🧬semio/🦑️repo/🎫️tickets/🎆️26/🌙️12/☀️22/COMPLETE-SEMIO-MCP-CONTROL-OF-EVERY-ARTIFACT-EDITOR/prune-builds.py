# 🧹️ Deletes superseded units of the native build folder: per crate, kind of output and dependency-free name only the newest two stay; test programs over 30 MB go once they are an hour old (they are linked again when needed). python3 prune-builds.py [--dry-run] [build folder …]
import os,sys,shutil,collections,time
folders=[a for a in sys.argv[1:] if not a.startswith('--')] or ['/Users/ueli/Documents/semio/.cache/native-mcp/'+f for f in ('b/debug/build','b/live/build','models/b/wasm32-wasip2/prototype/build','models/b/prototype/build')]
groups=collections.defaultdict(list); total=0
for b,package in [(b,package) for b in folders if os.path.isdir(b) for package in os.listdir(b)]:
    for unit in os.listdir(f'{b}/{package}'):
        d=f'{b}/{package}/{unit}'; kinds=set(); size=0; newest=0
        for r,_,files in os.walk(d):
            for n in files:
                try: s=os.lstat(f'{r}/{n}')
                except OSError: continue
                size+=s.st_blocks*512; newest=max(newest,s.st_mtime)
                if r.endswith('/out'): kinds.add(n.rsplit('.',1)[-1] if '.' in n else 'exe')
        groups[b,package,tuple(sorted(kinds))].append((newest,size,d)); total+=size
freed=0; gone=0
for units in groups.values():
    for _,size,d in sorted(units,reverse=True)[2:]:
        freed+=size; gone+=1
        if '--dry-run' not in sys.argv: shutil.rmtree(d,ignore_errors=True)
print(f'{total/1e9:.1f} GB in build folder, {gone} superseded units, {freed/1e9:.1f} GB')
old=0; count=0
for r,_,files in (step for b in folders if os.path.isdir(b) for step in os.walk(b)):
    if not r.endswith('/out'): continue
    for n in files:
        try: s=os.lstat(f'{r}/{n}')
        except OSError: continue
        if '.' not in n and s.st_size>30e6 and time.time()-s.st_mtime>3600:
            old+=s.st_blocks*512; count+=1
            if '--dry-run' not in sys.argv: os.unlink(f'{r}/{n}')
print(f'{count} old test programs, {old/1e9:.1f} GB')
