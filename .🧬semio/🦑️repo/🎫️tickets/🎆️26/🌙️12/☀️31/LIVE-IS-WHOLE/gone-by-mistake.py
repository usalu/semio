"""🔎️ For paths live lacks although no journal knows a deletion: is it a loss? For each path: how it went (output of how-it-was-deleted.py), the commit that took it out, whether the same content or a file of the same name stands elsewhere on live, whether its crate or folder was taken over by a new one, and whether a file on live still names it. Reads only. Usage, from the checkout root: python3 -I gone-by-mistake.py <how.tsv> <change-sets' list> <out.tsv>"""
import collections,glob,hashlib,json,os,re,subprocess,sys
H,N,O=sys.argv[1:4];W='/Users/Shared/semio-store/v1/';G={}
for l in open(N,encoding='utf8'):
    c=l.rstrip('\n').split('\t');G[c[-1]]=c[0]
R=[l.rstrip('\n').split('\t') for l in open(H,encoding='utf8')];P={r[4] for r in R};git=lambda *a:subprocess.run(['git','-c','core.quotepath=off',*a],capture_output=True,text=True).stdout
last={}
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get('path') in P and r.get('sha256') and (r['path'] not in last or r['hlc']>last[r['path']][0]):last[r['path']]=(r['hlc'],r['sha256'])
IX=collections.defaultdict(list);NM=collections.defaultdict(list)
for l in git('ls-files','-s').split('\n'):
    if '\t' in l:
        h,p=l.split('\t',1)
        if '/🎫️tickets/' not in p or any('/🎫️tickets/' in x for x in P):IX[h.split()[1]].append(p);NM[os.path.basename(p)].append(p)
C={};h='';g=subprocess.Popen(['git','-c','core.quotepath=off','log','--no-renames','--diff-filter=D','--name-only','--format=%x01%h %ad','--date=format:%d.%m. %H:%M','HEAD'],stdout=subprocess.PIPE,text=True,encoding='utf8',errors='replace')
for l in g.stdout:
    l=l.rstrip('\n')
    if l[:1]=='\1':h=l[1:]
    elif l in P:C.setdefault(l,h)
T=[f for f in git('ls-files','--','*.rs','*.ts','*.tsx','*.toml','*.json','*.mts','*.mjs').split('\n') if f and '/🎫️tickets/' not in f and os.path.isfile(f) and os.path.getsize(f)<1<<20];need={os.path.basename(p) for p in P if os.path.basename(p) not in('🦀️.rs','🟦️.ts','🔣️.json','Cargo.toml','🟦️.tsx','package.json')};ask=collections.defaultdict(list);names={os.path.basename(p) for p in P};split=re.compile(r'["\'`]')
for f in T:
    x=open(f,encoding='utf8',errors='replace').read()
    for q in split.split(x):
        if len(q)<300 and '/' in q and q.rsplit('/',1)[-1] in names:
            for p in (os.path.normpath(os.path.join(os.path.dirname(f),q)),q):
                if p in P:ask[p].append(f)
K=collections.Counter();o=open(O,'w',encoding='utf8')
for r in R:
    p=r[4];s=last.get(p,('',''))[1];b=glob.glob(W+'blobs/'+s[:2]+'/'+s+'*') if s else [];d=open(b[0],'rb').read() if b else None;same=[x for x in IX[hashlib.sha1(b'blob %d\0'%len(d)+d).hexdigest()] if os.path.isfile(x)] if d is not None else [];name=[x for x in NM[os.path.basename(p)] if os.path.isfile(x)] if os.path.basename(p) in need else []
    t='ticket' if '/🎫️tickets/' in p else 'test or data' if re.search('🧪|test|fixture|cases|schema',p) else 'product'
    k='NAMED BY LIVE' if ask.get(p) else 'same content elsewhere on live' if same else 'same name elsewhere on live' if name else r[0]
    K[G.get(p,'?')[:34],t,k]+=1;o.write('\t'.join((k,t,G.get(p,'?')[:34],r[0],C.get(p,''),(ask.get(p) or same or name or [''])[0],r[5] if len(r)>5 else '',p))+'\n')
[print(n,' | '.join(k)) for k,n in sorted(K.items(),key=lambda x:(x[0][0],-x[1]))]
