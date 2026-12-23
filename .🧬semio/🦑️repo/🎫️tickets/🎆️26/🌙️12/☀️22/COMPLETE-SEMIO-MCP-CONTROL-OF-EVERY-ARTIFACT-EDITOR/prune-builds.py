# 🧹️ Deletes superseded units of the native build folder: per crate, kind of output and dependency-free name only the newest two stay. python3 prune-builds.py [--dry-run]
import os,sys,shutil,collections
b='/Users/ueli/Documents/semio/.cache/native-mcp/b/debug/build'
groups=collections.defaultdict(list); total=0
for package in os.listdir(b):
    for unit in os.listdir(f'{b}/{package}'):
        d=f'{b}/{package}/{unit}'; kinds=set(); size=0; newest=0
        for r,_,files in os.walk(d):
            for n in files:
                try: s=os.lstat(f'{r}/{n}')
                except OSError: continue
                size+=s.st_blocks*512; newest=max(newest,s.st_mtime)
                if r.endswith('/out'): kinds.add(n.rsplit('.',1)[-1] if '.' in n else 'exe')
        groups[package,tuple(sorted(kinds))].append((newest,size,d)); total+=size
freed=0; gone=0
for units in groups.values():
    for _,size,d in sorted(units,reverse=True)[2:]:
        freed+=size; gone+=1
        if '--dry-run' not in sys.argv: shutil.rmtree(d,ignore_errors=True)
print(f'{total/1e9:.1f} GB in build folder, {gone} superseded units, {freed/1e9:.1f} GB')
