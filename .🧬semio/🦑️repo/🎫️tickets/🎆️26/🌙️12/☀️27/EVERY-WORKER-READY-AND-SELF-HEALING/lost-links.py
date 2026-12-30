"""🔗️ Which set-aside edits of a machine belong to its packages: the newest text per path from `g1-<m>.lost.json` that live does not have, and that (1) names a new file of a package by a path live's text does not name, or (2) defines a public name the package uses and live's version of that file lacks, or mentions a name the package uses and no live source has (`live-words.txt` by live-words.py). Hub files only, one machine at a time, nothing written but `lost-needs.json` in each package. New files in no package count as package `(none)`. Usage: lost-links.py <m06>"""
import collections,glob,hashlib,json,os,re,sys,time
L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';m=sys.argv[1];Q=json.load(open(U+f'g1-{m}.lost.json'));N={}
for r in Q:
    if r.get('sha256') and not r.get('publishedAs') and (r['path'] not in N or r['eventMs']>N[r['path']]['eventMs']): N[r['path']]=r
P={};new={}
for d in sorted(glob.glob(L+m+'-bring-*-stage')):
    if not os.path.isfile(d+'/stage.json'): continue
    b=json.load(open(d+'/stage.json'))['bases'];n=os.path.basename(d)[len(m)+7:-6];P[n]=(d,b)
    for p,v in b.items():
        if v is None: new[p]=n
for e in json.load(open(U+f'bring-{m}/a.json')):
    if '🎫️tickets' not in e['path']: new.setdefault(e['path'],'(none)')
D=re.compile(r"^\s*(?:#\[[^\]]*\]\s*)*pub(?:\([^)]*\))?\s+(?:async\s+|unsafe\s+|const\s+)*(?:fn|struct|enum|trait|type|mod|static|const)\s+([A-Za-z_]\w{6,})|^export\s+(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const|let|function\*?|class|interface|type|enum)\s+([A-Za-z_]\w{6,})|^\s*([A-Z]\w{6,})\s*[({,]",re.M);S=re.compile(r"""["'`]([^"'`\n]{2,300}?)["'`]""");W=re.compile(r'[A-Za-z_]\w{6,}');T=lambda f:open(f,errors='replace').read()
words={}
for n,(d,b) in P.items():
    s=set()
    for p in b:
        if p.endswith(('.rs','.ts','.tsx','.mjs')): s|=set(W.findall(T(d+'/tree/'+p)))
    words[n]=s
LIVE=set(open(U+'live-words.txt').read().split('\n'));K=lambda t:set(re.findall(r'[A-Za-z_]\w{6,}',re.sub(r'//[^\n]*|"(?:[^"\\\n]|\\.)*"','',t),re.A));nowhere={}
for n,(d,b) in P.items():
    use,own=set(),set()
    for p in b:
        if p.endswith(('.rs','.ts','.tsx','.mjs')): t=T(d+'/tree/'+p);use|=K(t);own|={y for z in D.findall(t) for y in z if y}|set(re.findall(r'(?:let|mut|const|fn|struct|enum|trait|type|mod|for|as|\|)\s+([A-Za-z_]\w{6,})|([A-Za-z_]\w{6,})\s*(?::|=>|=)',t,re.A) and [y for z in re.findall(r'(?:let|mut|const|fn|struct|enum|trait|type|mod|for|as|\|)\s+([A-Za-z_]\w{6,})|([A-Za-z_]\w{6,})\s*(?::|=>|=)',t,re.A) for y in z if y])
    nowhere[n]=use-own-LIVE
def links(t,p):
    a=os.path.dirname(p);o=set()
    for s in S.findall(t):
        if '/' in s or s.endswith(('.rs','.ts','.tsx','.json')):
            q=os.path.normpath(os.path.join(a,s));o|={x for x in(q,q+'.ts',q+'.tsx') if x in new}
    return o
out=collections.defaultdict(list);c=collections.Counter()
for p,r in N.items():
    f=U+'texts/'+r['sha256'];c['set-aside texts']+=1
    if not os.path.isfile(f): c['text not on the hub']+=1;continue
    if os.path.isfile(R+p) and hashlib.sha256(open(R+p,'rb').read()).hexdigest()==r['sha256']: c['live has it']+=1;continue
    if any(p in b for _,b in P.values()): c['the package has the file already']+=1
    t=T(f);l=T(R+p) if os.path.isfile(R+p) else '';k=links(t,p)-links(l,p);F=lambda x:{y for z in D.findall(x) for y in z if y};nm=F(t)-F(l)-set(W.findall(l));hit=collections.defaultdict(lambda:[set(),set()])
    for x in k: hit[new[x]][0].add(x)
    for n,w in words.items():
        u=nm&w
        if u: hit[n][1]|=u
    kt=K(t)
    for n,z in nowhere.items():
        u=kt&z
        if u: hit[n][1]|=u
    for n,(x,u) in hit.items(): out[n].append({'path':p,'sha256':r['sha256'],'written':r['writtenMs'],'aside':r['eventMs'],'names new files':sorted(x),'defines':sorted(u),'nowhere else':sorted(u&nowhere.get(n,set()))})
    c['belongs to a package' if hit else 'names nothing of a package']+=1
print(time.strftime('%T'),m,dict(c))
for n,z in nowhere.items():
    f={x for e in out[n] for x in e['nowhere else']}
    if z: print('   names used and nowhere defined:',n,len(z),'| found in set-aside edits',len(f),'| still open',sorted(z-f)[:8])
    open(P[n][0]+'/names-nowhere.txt','w').write('\n'.join(sorted(z-f))+'\n')
for n,v in sorted(out.items(),key=lambda x:-len(x[1])):
    v.sort(key=lambda e:-len(e['names new files'])*3-len(e['nowhere else'])*3-len(e['defines'])/10)
    if n in P: json.dump(v,open(P[n][0]+'/lost-needs.json','w'),ensure_ascii=False,indent=0)
    else: json.dump(v,open(U+f'bring-{m}/lost-needs-none.json','w'),ensure_ascii=False,indent=0)
    print('  ',n,len(v),'edits | name',len({x for e in v for x in e['names new files']}),'new files | strongest:',[(e['path'][-60:],len(e['names new files']),e['nowhere else'][:4]) for e in v[:3]])
