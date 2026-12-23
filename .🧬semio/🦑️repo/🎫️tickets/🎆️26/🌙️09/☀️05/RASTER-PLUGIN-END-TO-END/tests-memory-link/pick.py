"""🧺️ Picks the rlibs and root symbols that relink one existing test program. Usage: TM=<work folder> pick.py <test program> <lane build folder>"""
import os,sys,glob,struct,subprocess,collections
TM=os.path.abspath(os.environ['TM'])
B=os.path.abspath(sys.argv[1])
want=set(l.split()[-1] for l in subprocess.run(['nm','-a',B],capture_output=True,text=True).stdout.splitlines() if len(l.split())==3 and l.split()[1] in 'tTsSdDbB')
def index(p):
    with open(p,'rb') as f:
        head=f.read(8+60)
        size=int(head[8+48:8+58]); name=head[8:24].rstrip()
        body=f.read(size)
    if name.startswith(b'#1/'): l=int(name[3:]); name=body[:l].rstrip(b'\0'); body=body[l:]
    if not name.startswith(b'__.SYMDEF'): return set()
    w=8 if b'64' in name else 4; fmt='<Q' if w==8 else '<I'
    n=struct.unpack_from(fmt,body,0)[0]; strat=w+n+w
    tab=body[strat:]
    out=set()
    for i in range(n//(2*w)):
        x=struct.unpack_from(fmt,body,w+i*2*w)[0]
        out.add(tab[x:tab.index(b'\0',x)].decode())
    return out
os.chdir(sys.argv[2])
pk=collections.defaultdict(list)
for p in glob.glob('*/*/out/*.rlib'): pk[p.split('/')[0]].append(p)
chosen=[]; covered=set()
for k,v in pk.items():
    seen=set(); best=(0,None,None)
    for p in v:
        st=os.stat(p)
        if st.st_ino in seen: continue
        seen.add(st.st_ino)
        hit=index(p)&want
        if len(hit)>best[0]: best=(len(hit),p,hit)
    if best[1]: chosen.append(os.path.abspath(best[1])); covered|=best[2]
print('binary defined',len(want),'covered',len(covered),'rlibs',len(chosen),'GiB',sum(map(os.path.getsize,chosen))/2**30)
open(TM+'/inputs.txt','w').write('\n'.join(chosen))
open(TM+'/roots.txt','w').write('\n'.join(sorted(covered)))
