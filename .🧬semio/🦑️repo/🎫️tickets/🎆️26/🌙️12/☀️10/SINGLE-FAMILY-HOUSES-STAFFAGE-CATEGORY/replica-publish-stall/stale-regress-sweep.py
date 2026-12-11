import sys,os,hashlib,stat,time,datetime,collections,importlib.util
a=sys.argv[1:];apply='--apply' in a;sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s',d+'/stale-revert-sentinel.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
m.db.execute('pragma busy_timeout=120000')
lo=int((time.time()-48*3600)*1000)
held=set()
try:held={l.strip() for l in open(d+'/held-paths.txt') if l.strip()}
except Exception:pass
for x in a:
    if x.startswith('--since='):
        h,mi=map(int,x[8:].split(':'));lo=int(datetime.datetime.now().replace(hour=h,minute=mi,second=0).timestamp()*1000)
ps=[r[0] for r in m.db.execute('select distinct path from ev where ms>=?',(lo,))]
cnt=collections.Counter();out=[]
for p in ps:
    f=m.R+p;C=m.sha(f)
    if not C:continue
    rows=m.db.execute('select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq,hlc',(p,)).fetchall()
    N=rows[-1]
    if N[4]!='put' or N[5]!=C or not N[6] or N[6]==C:cnt['n/a']+=1;continue
    puts=[r for r in rows if r[4]=='put'];first={}
    for r in puts:first.setdefault(r[5],r)
    if first[C][0]==N[0]:cnt['genuine-new-content']+=1;continue
    H=N[6]
    if H not in first:cnt['base-unknown']+=1;continue
    ch=collections.defaultdict(set)
    for sh,r in first.items():
        if r[6]:ch[r[6]].add(sh)
    desc=set();st=[C]
    while st:
        for x in ch.get(st.pop(),()):
            if x not in desc and x!=C:desc.add(x);st.append(x)
    if H not in desc or first[H][1]<=first[C][1]:
        sup=[sh for sh,r in first.items() if sh!=C and r[1]>first[C][1] and r[3] not in m.FOUR and sh not in ch.get(C,()) and any(q[5]==sh and q[1]>max([w[1] for w in puts if w[5]==C and w[3]!=N[3]]+[0]) for q in puts)]
        if sup and first[C][3]!=N[3]:
            tg=max(sup,key=lambda x:(first[x][1],first[x][2]));cnt['superseded-own-put(report-only)']+=1;out.append((p,N[3],m.fmt(N[1]),C[:8],'SUPERSEDED-BY',tg[:8],first[tg][3]))
        else:cnt['base-not-newer-descendant']+=1
        continue
    if first[H][3]==N[3]:cnt['base-by-same-origin']+=1;continue
    sub={H};st=[H]
    while st:
        for x in ch.get(st.pop(),()):
            if x not in sub:sub.add(x);st.append(x)
    leaves=[x for x in sub if not ch.get(x)] or [H]
    tg=max(leaves,key=lambda x:(first[x][1],first[x][2]))
    if first[tg][3] in m.FOUR and first[tg][3]==N[3]:cnt['target-by-stale-origin']+=1;continue
    try:dd=open(m.V+'blobs/'+tg[:2]+'/'+tg,'rb').read()
    except Exception:cnt['blob-missing']+=1;continue
    if hashlib.sha256(dd).hexdigest()!=tg:cnt['blob-corrupt']+=1;continue
    st_='would-restore'
    if apply and (m.report_only(p) or p in held or m.recent(f) or m.bad_target(first[tg][1])):
        st_='skipped(report-only/held/recent/window)'
    elif apply:
        t=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode);open(t,'wb').write(dd);os.chmod(t,mode)
        if m.sha(f)!=C:os.remove(t);cnt['edited-during']+=1;continue
        os.replace(t,f);st_='restored'
        open(m.LOG,'a').write('| regress | `%s` | %s put %s regressed to %s over base %s | - | %s | %s | %s | |\n'%(p,N[3],m.fmt(N[1]),C[:8],H[:8],tg[:12],first[tg][3],m.fmt(first[tg][1])))
    cnt[st_]+=1;out.append((p,N[3],m.fmt(N[1]),C[:8],H[:8],tg[:8],first[tg][3]))
print(len(ps),dict(cnt))
for o in out:print(*o)
