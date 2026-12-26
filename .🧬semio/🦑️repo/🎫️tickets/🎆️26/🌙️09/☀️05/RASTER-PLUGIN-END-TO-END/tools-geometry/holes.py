import os, sys, datetime
LIVE='/Users/ueli/Documents/semio'
SKIP={".cache","node_modules",".git",".nx","target","dist","__pycache__","🗑️generated",".venv"}
ROOT={"--help","--help.pub",".🧬semio",".attempts",".boot-recovery-guards"}
def files(root):
    out=set()
    for base,dirs,names in os.walk(root):
        top=base==root
        dirs[:]=[d for d in dirs if d not in SKIP and not d.startswith("bazel-") and not (top and d in ROOT) and not os.path.islink(os.path.join(base,d))]
        for n in names:
            f=os.path.join(base,n)
            if not os.path.islink(f) and not (top and n in ROOT): out.add(os.path.relpath(f,root))
    return out
live=files(LIVE)
for tree, born in (('/private/tmp/l2n','2026-12-24 14:00'),('/private/tmp/lv','2026-12-24 15:27')):
    born=datetime.datetime.strptime(born,'%Y-%m-%d %H:%M').timestamp()
    have=files(tree)
    miss=sorted(p for p in live-have if os.path.getmtime(os.path.join(LIVE,p))<born)
    print(tree,'files',len(have),'| in live, older than the tree, missing:',len(miss))
    for p in miss[:20]: print('   ',p)

a=datetime.datetime(2026,12,25,0,30).timestamp(); b=datetime.datetime(2026,12,25,0,45).timestamp()
def parent_mtime(tree,p):
    d=os.path.dirname(os.path.join(tree,p))
    while not os.path.isdir(d): d=os.path.dirname(d)
    return os.path.getmtime(d)
print('---')
for tree in ('/private/tmp/l2n','/private/tmp/lv'):
    miss=sorted(live-files(tree))
    hit=[p for p in miss if a<=parent_mtime(tree,p)<=b]
    in_l2=[p for p in miss if os.path.isfile(os.path.join('/private/tmp/l2',p))]
    print(tree,'missing',len(miss),'| parent touched by the cleaner:',len(hit),'| present in l2:',len(in_l2))
    for p in hit[:30]: print('   ',p)
