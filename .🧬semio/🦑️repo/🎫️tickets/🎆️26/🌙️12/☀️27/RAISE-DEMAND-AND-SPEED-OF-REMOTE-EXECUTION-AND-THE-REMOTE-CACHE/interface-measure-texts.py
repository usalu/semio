import json,os,re,collections,hashlib,subprocess
A='/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/main/ac/';O=os.path.expanduser('~/.cache/semio/cas/v1/o/');B='/Users/Shared/semio-store/v1/blobs/';OUT='/private/tmp/claude-501/s/188203745043/scratchpad/texts/';os.makedirs(OUT,exist_ok=True)
U=[json.loads(l) for l in open('/Users/ueli/.local/share/semio/rce-logs/20261231/units.jsonl')];now=max(u['at'] or 0 for u in U);S=collections.defaultdict(list)
for u in U:
    if u['at'] and now-u['at']<86400e3 and u['parts']:S[u['slot']].append(u)
def full(u):
    b=open(A+u['key'][:2]+'/'+u['key'],'rb').read();h=re.search(rb'@([0-9a-f]{64})',b[b.find(b'unit.json'):][:90]).group(1).decode();j=json.loads(open(O+h[:2]+'/'+h[2:]).read());return {r['path']:r['sha256'] for r in j['dependencies']}
stat=collections.Counter();magic=collections.Counter();done={}
def text(p,h):
    if h in done:return done[h]
    done[h]=None
    for q in(O+h[:2]+'/'+h[2:],B+h[:2]+'/'+h,os.path.normpath('/Users/ueli/Documents/semio/'+p) if not p.startswith('@@') else ''):
        if not q or not os.path.exists(q):continue
        d=open(q,'rb').read()
        if hashlib.sha256(d).hexdigest()!=h and d[:4]==b'\x28\xb5\x2f\xfd':magic['zstd']+=1;d=subprocess.run(['zstd','-dc'],input=d,capture_output=True).stdout
        if hashlib.sha256(d).hexdigest()==h:
            open(OUT+h,'wb').write(d);done[h]=OUT+h;stat[q.split('/')[2]+q.split('/')[3][:12]]+=1;break
    return done[h]
rows=[];seen=set()
for s,v in S.items():
    v.sort(key=lambda u:u['at'])
    for a,b in zip(v,v[1:]):
        if a['deps']==b['deps']:continue
        k=(a['crate'],json.dumps(a['deps'],sort_keys=True),json.dumps(b['deps'],sort_keys=True))
        if k in seen:continue
        seen.add(k)
        try:x,y=full(a),full(b)
        except (OSError,AttributeError,ValueError):stat['unit gone']+=1;continue
        rows.append(dict(crate=a['crate'],keys=[a['key'],b['key']],slot=s,a=[[p,text(p,h)] for p,h in x.items() if y.get(p)!=h],b=[[p,text(p,h)] for p,h in y.items() if x.get(p)!=h]))
json.dump(rows,open('/private/tmp/claude-501/s/188203745043/scratchpad/changes2.json','w'))
ok=[r for r in rows if all(t for _,t in r['a']+r['b'])];print(len(rows),'changes,',len(ok),'with all texts',stat,magic)
