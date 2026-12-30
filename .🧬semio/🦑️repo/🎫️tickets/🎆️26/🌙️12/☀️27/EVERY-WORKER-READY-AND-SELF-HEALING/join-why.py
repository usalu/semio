"""🔬 Who made live's side of a machine's joins: for each `join` path all journal entries (author, time, text, base) after the machine's base, and whether live's text is older than the base (known in the journals before it) — then live has nobody's work and the machine's text wins. Table `why(path,live_older,authors,first,last,puts)`. Usage: join-why.py <m05> [path part …]"""
import collections,glob,json,os,sqlite3,sys,time
m=sys.argv[1];A=sys.argv[2:];S='/Users/Shared/semio-store/v1/origins/';db=sqlite3.connect(os.path.expanduser(f'~/.local/share/semio/{m}-unsent.sqlite'),timeout=600);V={p:(b,l) for p,b,l in db.execute("select path,base,live from verdict where verdict='join'") if not A or any(a in p for a in A)};E=collections.defaultdict(list)
for f in glob.glob(S+'*/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"path":"' not in l: continue
        q=l[l.find('"path":"')+8:];q=q[:q.find('"')]
        if q not in V: continue
        e=json.loads(l);E[q].append((e['hlc'],e['hlc'].split('-',2)[2],e['operation'],e.get('sha256'),e.get('base')))
db.executescript('drop table if exists why;create table why(path text primary key,live_older int,authors text,first text,last text,puts int)');C=collections.Counter();Z=collections.Counter();ex=[]
for p,(b,l) in V.items():
    x=sorted(E[p]);i=max((k for k,e in enumerate(x) if e[3]==b),default=-1);pre=x[:i+1];post=x[i+1:]
    if i<0: post=x;pre=[]
    olds={e[3] for e in pre}|{e[4] for e in pre};olds.discard(b);older=l in olds;t=lambda h:time.strftime('%d.%m. %H:%M',time.localtime(int(h[:13])/1000))
    au=collections.Counter(e[1] for e in post);k='live is OLDER than the base' if older else 'live is new work';C[k]+=1
    db.execute('insert into why values(?,?,?,?,?,?)',(p,older,','.join(au),t(post[0][0]) if post else '',t(post[-1][0]) if post else '',len(post)))
    if post: Z[(k,post[-1][1],t(post[-1][0])[:9])]+=1
    if len(ex)<4 and not older: ex.append((p[-100:],[(t(e[0]),e[1],(e[3] or '')[:6],(e[4] or '')[:6]) for e in x[-5:]],'base',b[:6],'live',l[:6]))
db.commit();print(len(V),dict(C));[print('  ',n,*k) for k,n in Z.most_common(24)];[print(e) for e in ex]
