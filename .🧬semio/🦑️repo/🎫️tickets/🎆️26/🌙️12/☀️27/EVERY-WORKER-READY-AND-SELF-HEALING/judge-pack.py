"""⚖️ Sorts a machine's packed texts (`<m>-unsent.sqlite`): for every file its base is the fleet's head at the machine's own cursors (what it had applied when its sync stopped). Verdicts: `old-version` a text the journals know (nobody's edit), `clean` live still is the base, `join` live went on, `new`, `new-live-has-other` both made one, `gone-on-live` the fleet deleted it after the base, `same` equal to live by now. Table `verdict(path,verdict,sha256,base,live,mtime_ms,why)`. Usage: judge-pack.py <m05>"""
import collections,glob,hashlib,json,os,sqlite3,subprocess,sys,time
m=sys.argv[1];o='g1-'+m;S='/Users/Shared/semio-store/v1/';R='/Users/ueli/Documents/semio/';db=sqlite3.connect(os.path.expanduser(f'~/.local/share/semio/{m}-unsent.sqlite'),timeout=600);F={p:(h,w) for p,h,w in db.execute('select path,sha256,mtime_ms from files')};cur=json.load(open(S+f'origins/{o}/attest.json'))['cursors'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None;t0=time.time()
seen=collections.defaultdict(set);before={};after={};old=None
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    g=f.split('/')[-3];seg=int(os.path.basename(f)[:-6]);c=cur.get(g,{});k=(c.get('segment',-1),c.get('bytes',0));pos=0
    for l in open(f,'rb'):
        pos+=len(l);i=l.find(b'"path":"')
        if i<0: continue
        q=l[i+8:l.find(b'"',i+8)].decode(errors='replace')
        if '\\' not in q and q not in F: continue
        try:e=json.loads(l)
        except ValueError: continue
        p=e['path']
        if p not in F: continue
        s=e.get('sha256') if e['operation']=='put' else 'DELETE'
        if g!=o or seg<k[0] or True:
            if s!='DELETE': seen[p].add(s)
            if e.get('base'): seen[p].add(e['base'])
        inside=g==o or (seg,pos)<=k
        if inside:
            if e['hlc']>before.get(p,('',))[0]: before[p]=(e['hlc'],s,g)
        elif p not in after or e['hlc']<after[p][0]: after[p]=(e['hlc'],s,e.get('base'),g)
env={**os.environ,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'}
KEPT={x for (x,) in db.execute('select sha256 from texts')};N=collections.Counter();rows=[]
for p,(s,w) in F.items():
    l=h(R+p);b=before.get(p,(0,None,0))[1];why='head at the cursor'
    if b is None and p in after and after[p][2]: b=after[p][2];why='base named by the first later entry'
    if b is None and p not in after and l: b=l;why='no entry since: live is the base'
    if b is None and p in after: why='no base known'
    if s==l or l and s not in KEPT and not os.path.isfile(S+f'blobs/{s[:2]}/{s}'): v='same'
    elif s in seen[p] and s!=b or s==b: v='old-version'
    elif b in(None,'DELETE'): v='new' if l is None else 'new-live-has-other'
    elif l is None: v='gone-on-live'
    elif l==b: v='clean'
    else: v='join'
    if v=='new' and p in after and after[p][1]=='DELETE': v='gone-on-live'
    N[v]+=1;rows.append((p,v,s,b,l,w,why))
db.executescript('drop table if exists verdict;create table verdict(path text primary key,verdict text,sha256 text,base text,live text,mtime_ms int,why text)');db.executemany('insert into verdict values(?,?,?,?,?,?,?)',rows);db.commit()
print(time.strftime('%T'),len(F),dict(N),round(time.time()-t0),'s; journals reach back to',time.strftime('%d.%m.',time.localtime(min(int(open(f).readline()[20:33] or 0) if 0 else os.path.getmtime(f) for f in glob.glob(S+'origins/*/segments/*.jsonl')))))
A=collections.defaultdict(collections.Counter)
for p,v,*_ in rows: A['ticket' if '🎫️tickets' in p else '/'.join(p.split('/')[:3]) if p.count('/')>2 else 'root'][v]+=1
for a,c in sorted(A.items(),key=lambda x:-sum(x[1].values()))[:16]: print('  ',a,dict(c))
print(collections.Counter((r[1],r[6]) for r in rows if r[1] in('clean','join','new-live-has-other')).most_common())
