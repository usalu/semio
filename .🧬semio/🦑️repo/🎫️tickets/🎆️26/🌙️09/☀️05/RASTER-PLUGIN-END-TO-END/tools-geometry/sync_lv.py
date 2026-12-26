import os,json,shutil,sys,hashlib,collections
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
LIVE='/Users/ueli/Documents/semio'; H='/private/tmp/lv'; OUT='/private/tmp/claude-501/s/410251243752/scratchpad/landing/out'
SKIP={'.cache','node_modules','.git','.nx','target','dist','__pycache__','🗑️generated','.venv'}
ROOT_SKIP={'--help','--help.pub','.🧬semio','.attempts','.boot-recovery-guards','w'}
def walk(root):
    found={}
    for base,dirs,files in os.walk(root):
        top=base==root
        dirs[:]=[d for d in dirs if d not in SKIP and not d.startswith('bazel-') and not(top and d in ROOT_SKIP) and not os.path.islink(os.path.join(base,d))]
        for n in files:
            full=os.path.join(base,n)
            if not os.path.islink(full) and not(top and n in ROOT_SKIP): found[os.path.relpath(full,root)]=os.stat(full)
    return found
live,mine=walk(LIVE),walk(H)
c=collections.Counter()
for p,s in live.items():
    m=mine.get(p)
    if m is None or m.st_size!=s.st_size or int(m.st_mtime)!=int(s.st_mtime):
        t=os.path.join(H,p); os.makedirs(os.path.dirname(t),exist_ok=True); shutil.copy2(os.path.join(LIVE,p),t); c['copied']+=1
for p in mine:
    if p not in live: os.remove(os.path.join(H,p)); c['removed']+=1
E=[]
for part in ('a','b'):
    for e in E:
        if e['part']!=part: continue
        t=os.path.join(H,e['path'])
        if e['action']=='delete':
            if os.path.exists(t): os.remove(t); c['deleted']+=1
        else:
            os.makedirs(os.path.dirname(t),exist_ok=True); shutil.copyfile(os.path.join(OUT,part,e['path']),t); c['overlaid']+=1
print(dict(c))
