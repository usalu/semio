# 🧹️ Deletes test programs over 30 MB that are an hour old from the native build folders (they are linked again when needed). No unit is deleted for having newer siblings: Cargo keeps one unit per feature set, profile and target under one package name (serde alone has 14 in the plugin builds), and deleting one makes everything above it compile again. python3 prune-builds.py [--dry-run] [build folder …]
import os,sys,time
folders=[a for a in sys.argv[1:] if not a.startswith('--')] or ['/Users/ueli/Documents/semio/.cache/native-mcp/'+f for f in ('b/debug/build','b/live/build')]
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
