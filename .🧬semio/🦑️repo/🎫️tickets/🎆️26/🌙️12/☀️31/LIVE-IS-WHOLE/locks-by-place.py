"""🔐️ Cuts the lock watcher's waiting stage into held stages by place, at most twenty locks each: first the locks that change only the three lines of semio-plugin-decl-projection, then the rest, block last. Leaves out the hub's own lock, nest, acoustic, energy, everything over 1 MiB, every lock whose live text moved, and every lock of which a running Mac has a text that is neither live's, nor the stage's, nor one that live had before. Sizes are compared first and only locks of another size are read; the look at every text is fast-landings'. A Mac that gives no answer stops it. Usage, from the checkout root: python3 -I locks-by-place.py plan|lay"""
import collections,hashlib,json,os,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
S=os.path.expanduser('~/.local/share/semio/');W=S+'lock-watch-locks-stage/';F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/'
MACS=['g1-'+m for m in('m01','m07','m10','m14','m15','m16','m18','m21')];MOST=20;BIG=2**20;NOT=('🪺️nest','🔊️acoustic','🔋️energy');LAST='🧱️block'
CRATE='semio-plugin-decl-projection';THREE={' "semio-framework-pack-json",',' "semio-framework-tool-run",',' "semio-framework-tool-run-presentation",'}
lay=sys.argv[1]=='lay';sha=lambda b:hashlib.sha256(b).hexdigest()
def entries(t):return {x.split('name = "')[1].split('"')[0]+'|'+x.split('version = "')[1].split('"')[0]:set(x.strip().split('\n')) for x in t.split('[[package]]')[1:]}
def small(o,n):
    o,n=entries(o),entries(n);c=[k for k in o.keys()|n.keys() if o.get(k)!=n.get(k)]
    return len(c)==1 and c[0].startswith(CRATE+'|') and c[0] in o and c[0] in n and n[c[0]]-o[c[0]]==THREE and not o[c[0]]-n[c[0]]
def before(p):
    r=subprocess.run(['git','--no-optional-locks','log','-8','--format=%H','--',p],capture_output=True,text=True,check=True).stdout.split()
    return {sha(subprocess.run(['git','--no-optional-locks','show',c+':'+p],capture_output=True).stdout) for c in r}
place=lambda p:'/'.join(p.split('/')[:3]) if p.startswith('✏️s/🔌️plugins/') else '/'.join(p.split('/')[:2])
bases=json.load(open(W+'stage.json'))['bases'];out=collections.defaultdict(list);new={};live={}
for p,b in bases.items():
    n=open(W+'tree/'+p,'rb').read();o=open(p,'rb').read() if os.path.isfile(p) else b'';b=b if isinstance(b,(str,type(None))) else b.get('sha256')
    why='the hub, no for today' if p=='🌎️hub/Cargo.lock' else 'nest, acoustic or energy' if any(x in p for x in NOT) else 'over 1 MiB' if max(len(n),len(o))>BIG else 'live moved' if sha(o)!=b else ''
    if why:out[why].append(p)
    else:new[p]=n;live[p]=o
def texts(m):
    d=ask_mac.listing(m,sorted({os.path.dirname(p) for p in new}));z={p:next((e for e in d.get(os.path.dirname(p)) or [] if e[0]=='Cargo.lock'),None) for p in new}
    odd=sorted(p for p,e in z.items() if e and e[2] not in(len(live[p]),len(new[p])));got=ask_mac.read(m,odd) if odd else {};print(time.strftime('%T'),m,sum(map(bool,z.values())),'locks there,',len(odd),'of another size',flush=True);return got
have={m:texts(m) for m in MACS};own=collections.defaultdict(list);old={}
for p in list(new):
    for m in MACS:
        r=have[m].get(p)
        if r and r['sha256'] not in(sha(live[p]),sha(new[p])):
            if p not in old:old[p]=before(p)
            if r['sha256'] not in old[p]:own[p].append(m+' '+time.strftime('%d. %H:%M',time.localtime(r['mtimeMs']/1000)))
for p in own:out['a Mac has one of its own'].append(p);del new[p]
rank=lambda p:(2 if LAST in p else 0 if small(live[p].decode(),new[p].decode()) else 1,place(p),p);groups=collections.defaultdict(list)
for p in sorted(new,key=rank):groups[rank(p)[:2]].append(p)
B=[]
for (k,g),ps in sorted(groups.items()):
    for i in range(0,len(ps),MOST):
        part=ps[i:i+MOST]
        if B and B[-1][0]==k and len(B[-1][1])+len(part)<=MOST:B[-1][1].extend(part);B[-1][2].append(g)
        else:B.append([k,part,[g]])
print(time.strftime('%T'),len(bases),'waiting;',len(new),'to go in',len(B),'stages; left out:',{k:len(v) for k,v in out.items()})
for p,m in own.items():print('   own:',p[-80:],m)
sums=[]
for i,(k,ps,g) in enumerate(B,1):
    n=f'locks-by-place-{i:02d}';print('  ',n,len(ps),('only the three lines','more than the three lines','block')[k],[x.split('/')[-1] for x in g])
    if not lay:continue
    h=subprocess.run(['python3','-I',F+'held.py','--hold',n,'laid by live-is-whole, waits for its GO and the last look of fast-landings'],capture_output=True,text=True)
    if h.returncode:sys.exit('NOT LAID, no hold: '+(h.stderr or h.stdout)[-200:])
    d=S+n+'-stage/';shutil.rmtree(d,ignore_errors=True)
    for p in ps:os.makedirs(os.path.dirname(d+'tree/'+p),exist_ok=True);open(d+'tree/'+p,'wb').write(new[p])
    json.dump({'version':1,'id':n,'lane':'agent','laidBy':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'title':'Locks that follow the manifests on live, from the lock watcher','after':[],'deletes':[],'bases':{p:bases[p] for p in ps}},open(d+'stage.json','w'),ensure_ascii=False,indent=1)
    r=subprocess.run(['python3','-I',F+'stage-sum.py',n+'-stage'],capture_output=True,text=True)
    if r.returncode:sys.exit('NO SUM for '+n+': '+(r.stdout+r.stderr)[-200:])
    sums.append([n,r.stdout.split()[0],str(len(ps))])
if lay:open(T+'/locks-by-place-sums.tsv','w',encoding='utf8').write(''.join('\t'.join(r)+'\n' for r in sums));print(len(sums),'sums in locks-by-place-sums.tsv')
