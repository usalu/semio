"""🛟 Puts the held files of a machine that `join-by-cursor.py` joined cleanly (and of which no other machine has a different unsent text) into its packages, on live's text of now; then lets the files back in that waited only for them, round after round. Afterwards run `packages-mend.py <m>` once more. Usage: rescue-held.py <m12>"""
import collections,glob,hashlib,json,os,re,shutil,sys,time
m=sys.argv[1];L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';P={os.path.basename(d)[len(m)+7:-6]:d for d in glob.glob(L+m+'-bring-*-stage') if os.path.isfile(d+'/stage.json')};J={n:json.load(open(d+'/stage.json')) for n,d in P.items()};W={n:json.load(open(d+'/waits.json')) if os.path.isfile(d+'/waits.json') else {} for n,d in P.items()};c={e['path']:e for e in json.load(open(U+f'bring-{m}/c.json'))};h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest()
def area(p):
    if '📚️library/' in p: return 'repo-library'
    if '🛍️products/💻️os/' in p: return 'os-plugin' if '🔨️modules/🔌️plugin/' in p else 'os-renderer' if '📺️renderer/' in p else 'os-rest'
    if p.startswith('✏️s/🔌️plugins/'): return 'plugin-stdio' if '🗄️stdio/' in p else 'plugin-note' if '🗒️note/' in p else 'plugins-rest'
    if '🛍️products/' in p: return 'products'
    return 'framework' if p.startswith('🧰️framework/') else 'rest'
C=collections.Counter()
for o in json.load(open(U+f'bring-{m}/joined.json')):
    p=o['path']
    if o['state'] not in('clean','base-is-live') or 'another machine' in (o['reason'] or ''): continue
    if not os.path.isfile(R+p) or h(R+p)!=o['live']: C['live moved since']+=1;continue
    if re.search(r'(^|/)(Cargo\.lock|[^/]*\.lock)$',p): C['lock file left out']+=1;continue
    f=U+'texts/'+o['sha256'];f=f if os.path.isfile(f) else c[p]['text'];n=area(p)
    if h(f)!=o['sha256'] or n not in P: C['no text or package']+=1;continue
    t=P[n]+'/tree/'+p;os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copyfile(f,t);J[n]['bases'][p]=o['live'];C['joined in']+=1
while True:
    inn={p for n in P for p in J[n]['bases']};k=0
    for n in P:
        for p,x in list(W[n].items()):
            if x.startswith('needs') and all(q in inn for q in x.split('from the held ')[1].split('; ')):
                a=P[n]+'/waits/'+p;b=P[n]+'/tree/'+p
                if os.path.isfile(a): os.makedirs(os.path.dirname(b),exist_ok=True);os.replace(a,b);J[n]['bases'][p]=h(R+p) if os.path.isfile(R+p) else None;del W[n][p];k+=1
    C['back from waiting']+=k
    if not k: break
for n,d in P.items(): json.dump(J[n],open(d+'/stage.json','w'),ensure_ascii=False,indent=1);json.dump(W[n],open(d+'/waits.json','w'),ensure_ascii=False,indent=1)
print(time.strftime('%T'),m,dict(C),{n:(len(J[n]['bases']),len(W[n])) for n in P})
