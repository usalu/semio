"""Every journalled content that is neither live nor an ancestor of live, classified by a three-way merge; reads only."""
import pickle,hashlib,os,json,collections,time,subprocess,tempfile,re
ROOT='/Users/ueli/Documents/semio'; B='/Users/Shared/semio-store/v1/blobs/'
ev=pickle.load(open('journal.pickle','rb'))
def blob(h):
    try: return open(B+h[:2]+'/'+h,'rb').read()
    except OSError: return None
GENERATED=re.compile(r'(^|/)(🤖️generated|🗑️generated|node_modules|target|\.cache|\.git)(/|$)|(^|/)(Cargo\.lock|bun\.lock)$')
T=tempfile.mkdtemp()
def merge(base,ours,theirs):
    for n,d in (('o',ours),('b',base),('t',theirs)): open(T+'/'+n,'wb').write(d)
    r=subprocess.run(['git','merge-file','-p','-q',T+'/o',T+'/b',T+'/t'],capture_output=True,cwd=T)
    return r.returncode,r.stdout
out=[]; n=0
for p,events in ev.items():
    events.sort()
    shas={e[3] for e in events if e[2]=='put' and e[3]}
    if not shas: continue
    f=os.path.join(ROOT,p)
    try: live_data=open(f,'rb').read() if os.path.isfile(f) else None
    except OSError: live_data=None
    live=None if live_data is None else hashlib.sha256(live_data).hexdigest()
    if shas=={live}: continue
    bases=collections.defaultdict(set); first={}
    for h,o,op,sha,base in events:
        if op=='put' and sha:
            first.setdefault(sha,(h,o,base))
            if base and base!=sha: bases[sha].add(base)
    def ancestors(x):
        seen=set(); todo=[x]
        while todo:
            c=todo.pop()
            if c in seen or c is None: continue
            seen.add(c); todo+=bases.get(c,())
        return seen
    anc=ancestors(live) if live else set()
    if live is None:
        last=events[-1]
        if last[2]=='delete': continue
    dropped=[s for s in shas if s not in anc]
    if not dropped: continue
    inner=set()
    for s in dropped: inner|=ancestors(s)-{s}
    for tip in (s for s in dropped if s not in inner):
        h,o,base=first[tip]
        deleted=any(e[2]=='delete' and e[4]==tip for e in events)
        common=None; c=base; guard=0
        while c and guard<500:
            if c==live or c in anc: common=c; break
            c=next(iter(bases.get(c,())),None); guard+=1
        lh=next((e for e in reversed(events) if e[3]==live),None)
        row={'path':p,'loser':tip,'loserMachine':o,'loserMs':int(h.split('-')[0]),'winner':live,'winnerMachine':lh[1] if lh else None,'winnerMs':int(lh[0].split('-')[0]) if lh else None,'base':common}
        data=blob(tip)
        if deleted: row.update(cls='d',why='its machine deleted it later')
        elif GENERATED.search(p): row.update(cls='d',why='generated or lock file')
        elif data is None: row.update(cls='c',why='content not in the store')
        elif live is None:
            row.update(cls='b' if base is None else 'c',why='new file the hub does not have' if base is None else 'edit of a file that is not live')
        elif common is None: row.update(cls='c',why='live is not in the journal' if lh is None else 'no common base')
        elif blob(common) is None: row.update(cls='c',why='base not in the store')
        else:
            bd=blob(common)
            if b'\0' in bd or b'\0' in data or b'\0' in live_data: row.update(cls='c',why='binary')
            else:
                code,merged=merge(bd,live_data,data)
                if code==0 and merged==live_data: row.update(cls='a',why='contained in live')
                elif code==0: row.update(cls='b',why='merges cleanly')
                elif code>0 and code<128: row.update(cls='c',why=f'{code} conflicting regions')
                else: row.update(cls='c',why='merge failed')
        out.append(row); n+=1
json.dump(out,open('dropped.json','w'),ensure_ascii=False)
now=time.time()*1000
for label,age in (('last 3 h',3*3600e3),('last 24 h',24*3600e3),('all',1e15)):
    s=[r for r in out if now-r['loserMs']<age]
    print(label,len(s),'paths',len({r['path'] for r in s}),dict(sorted(collections.Counter(r['cls'] for r in s).items())))
c=collections.Counter((r['cls'],r['why'] if r['cls']!='c' or 'conflicting' not in r['why'] else 'conflicting regions') for r in out); print(c.most_common())
