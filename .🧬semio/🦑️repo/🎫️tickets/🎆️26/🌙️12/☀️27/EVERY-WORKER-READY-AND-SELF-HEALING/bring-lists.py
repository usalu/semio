"""🚚️ Splits the unsent work of one machine into what the hub can bring across and what stays held, from `<m>.judged.json` (judge-list.py), git and live as they are now. Hub files only, changes nothing.
a  new: live has no such file, no journal and not git knew it.
b  clean edit: live's text is the base of the edit (or live still has git's text and no journal ever named the path), and the edit was written after live's text came.
c  held, with the reason: clash, needs a merge, older than live's version, unknown base, deleted since, too large or binary, another machine has a different unsent text of the same path.
x  not for the repo: generated, caches, temporary and private files.
Writes `bring-<m>/{a,b,c,x}.json` in `unsealed-2026-12-29/` (path, sha256, text, written, base, live, reason, package). Usage: bring-lists.py <m08>"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';m=sys.argv[1];J=json.load(open(U+m+'.judged.json'));OLD=time.mktime((2026,12,14,0,0,0,0,0,-1))*1000;f=lambda t:time.strftime('%d.%m. %H:%M',time.localtime(t/1000));env={**os.environ,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'}
junk=re.compile(r'^units/|(^|/)sealed/(\.leases/)?[0-9a-f]{16}|-current-[0-9A-Za-z]{6}/|(^|/)(🗑️?generated|🤖️?generated|node_modules|target|dist|__pycache__|\.pytest_cache|\.venv|test-results|\.DS_Store|\.cache|[^/]*⚡️?cache|tmp|🏡️resident-fence)(/|$)|(^|/)\.[0-9a-f]{6,}$|%F0%9F|\.(log|lock|tmp|part|pyc)$|(^|/)(\.env[^/]*|settings\.local\.json|[^/]*\.(pem|key|p12))$|🚧️blockers/',re.I);locks=re.compile(r'(^|/)(Cargo|bun|uv)\.lock$')
G={}
for l in subprocess.run(['git','ls-tree','-r','-z','HEAD'],capture_output=True,cwd=R,env=env).stdout.decode().split('\0'):
    if l: h,p=l.split('\t',1);G[p]=h.split()[2]
other=collections.defaultdict(set);who=collections.defaultdict(set)
for g in glob.glob(U+'m??.judged.json'):
    n=os.path.basename(g)[:3]
    if n!=m:
        for r in json.load(open(g)):
            if r['state'] not in('equal-now','old-version','contained-in-live','text-missing'): other[r['path']].add(r['sha256']);who[r['path']].add(n)
L={}
for r in J:
    if r['path'] not in L or r['mtimeMs']>L[r['path']]['mtimeMs']: L[r['path']]=r
def pack(p):
    q=p.split('/');i=next((i for i,x in enumerate(q) if '🎫' in x),None)
    if i is not None: return '/'.join(q[:min(len(q)-1,i+5)])
    i=next((i for i,x in enumerate(q) if '🗿' in x),None)
    if i is not None: return '/'.join(q[:min(len(q)-1,i+2)])
    return '/'.join(q[:min(len(q)-1,5)]) or '(root)'
out={k:[] for k in 'abcx'};why=collections.Counter()
for p,r in sorted(L.items()):
    s=r['state'];w=r['mtimeMs'];b=open(R+p,'rb').read() if os.path.isfile(R+p) else None;now=hashlib.sha256(b).hexdigest() if b is not None else None;e={'path':p,'sha256':r['sha256'],'text':r['text'],'written':f(w),'writtenMs':w,'bytes':r.get('bytes'),'live':now,'package':pack(p)}
    if now==r['sha256']: why['already on live']+=1;continue
    if junk.search(p) or locks.search(p): k,t='x','lock file: to be made anew, never copied' if locks.search(p) else 'generated, cache, temporary or private'
    elif s in('text-missing','equal-now','contained-in-live'): why[s]+=1;continue
    elif other.get(p,set())-{r['sha256']}: k,t='c','another machine has a different unsent text: '+' '.join(sorted(who[p]))
    elif s=='old-version': k,t='c','only an older published text'
    elif s=='binary-or-large': k,t='c','binary or large'
    elif now is None:
        if s=='new' and p not in G: k,t=('a','new') if w>=OLD else ('c','old file live does not have, perhaps deleted long ago')
        else: k,t='c','live deleted it'
    elif s=='new': k,t='c','live has got such a file meanwhile'
    elif s=='live-is-base' and now==r.get('live'):
        k,t=('b','live is the base') if r.get('liveHlc') and w>int(r['liveHlc'][:13]) else ('c',"written before live's version came")
    elif s=='no-known-base' and not r.get('liveHlc') and now==r.get('live') and p in G and hashlib.sha1(b'blob %d\0'%len(b)+b).hexdigest()==G[p]: k,t='b',"live still has git's text"
    elif s=='clean-merge': k,t='c','merges cleanly, '+('written after' if r.get('liveHlc') and w>int(r['liveHlc'][:13]) else 'written BEFORE')+" live's version"
    elif s in('live-is-base',): k,t='c','live moved since the judging'
    else: k,t='c',{'conflict':'clash of the same lines','no-known-base':'base not known'}.get(s,s)
    e['reason']=t;out[k].append(e);why[k+' '+re.sub(r': .*','',t)]+=1
Q=[]
for k in 'ab':
    for e in out[k]:
        try: d=open(e['text'],'rb').read()
        except OSError: d=None
        if d is None or hashlib.sha256(d).hexdigest()!=e['sha256']: e['git']=None;Q.append((k,e,None));continue
        e['git']=hashlib.sha1(b'blob %d\0'%len(d)+d).hexdigest();Q.append((k,e,len(d)))
I=subprocess.run(['git','cat-file','--batch-check=%(objecttype)'],input='\n'.join((e['git'] or '0'*40) for _,e,_ in Q).encode(),capture_output=True,cwd=R,env=env).stdout.decode().split('\n')
for (k,e,n),t in zip(Q,I):
    h=None
    if n is None: h='text on the hub is missing or damaged'
    elif t=='blob' and k=='b': h='git already has this very text: an older state'
    elif t=='blob' and n>0: e['note']='git has the same text somewhere, perhaps a file that was moved'
    if h: out[k].remove(e);e['reason']=h;out['c'].append(e);why['c '+h]+=1;why[k+' '+('new' if k=='a' else {'live is the base':'live is the base',"live still has git's text":"live still has git's text"}.get(e.get('was') or '','(moved to c)'))]-=0
print('new files whose text git already has elsewhere:',sum('note' in e for e in out['a']))
D=U+'bring-'+m+'/';os.makedirs(D,exist_ok=True)
for k in out: json.dump(out[k],open(D+k+'.json','w'),ensure_ascii=False,indent=0)
print(time.strftime('%T'),m,{k:len(v) for k,v in out.items()},'judged list of',time.strftime('%H:%M',time.localtime(os.path.getmtime(U+m+'.judged.json'))))
for k,v in why.most_common(): print('  ',v,k)
P=collections.defaultdict(lambda:[0,0,0]);[P[e['package']].__setitem__('abc'.index(k),P[e['package']]['abc'.index(k)]+1) for k in 'abc' for e in out[k]]
print('packages',len(P),'without anything held',sum(not v[2] for v in P.values()));[print('  ',v,k[-115:]) for k,v in sorted(P.items(),key=lambda x:-sum(x[1][:2]))[:16]]
