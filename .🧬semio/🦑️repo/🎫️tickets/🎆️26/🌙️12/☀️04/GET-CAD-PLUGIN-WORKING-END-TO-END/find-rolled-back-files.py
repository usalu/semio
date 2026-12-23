"""↩️ Finds files that fell back to an older committed version (or vanished) while the last commit is newer. Usage: rollback.py <newer commit> <older commit> [--restore] <root>..."""
import json,os,subprocess,sys
a=sys.argv[1:];new,old=a[:2];restore='--restore' in a;roots=[x for x in a[2:] if x!='--restore']
G=lambda *x,i=None:subprocess.run(['git','-c','core.quotepath=false','--no-optional-locks',*x],input=i,capture_output=True).stdout
T=lambda c:{l.split('\t',1)[1]:(l.split()[0],l.split()[2]) for l in G('ls-tree','-r',c,'--',*roots).decode().split('\n') if '\t' in l}
n,o=T(new),T(old);ch=[p for p in n if n[p]!=o.get(p) and n[p][0]!='120000'];ex=[p for p in ch if os.path.isfile(p)]
h=dict(zip(ex,G('hash-object','--stdin-paths',i=('\n'.join(ex)+'\n').encode()).decode().split())) if ex else {}
back=[p for p in ch if (p in h and p in o and h[p]==o[p][1]) or not os.path.lexists(p)]
print('changed between the commits',len(ch),'fallen back',sum(p in h for p in back),'missing',sum(p not in h for p in back))
g=set(json.load(open(os.path.expanduser('~/.cache/semio-cad-ours/index.json'))))
for p in back:
    print('  ','missing' if p not in h else 'old    ','ours' if p in g else '    ',p[-120:])
    if restore:
        b=G('cat-file','blob',n[p][1]);os.makedirs(os.path.dirname(p),exist_ok=True);open(p+'.restore','wb').write(b);os.replace(p+'.restore',p)
if restore: print('restored',len(back))
