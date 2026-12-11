import sys,os,hashlib,stat,time,datetime,collections,importlib.util
a=sys.argv[1:];apply='--apply' in a;sys.argv=['x','none']
d=os.path.dirname(os.path.abspath(__file__))
s=importlib.util.spec_from_file_location('s',d+'/stale-revert-sentinel.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
lo=int((time.time()-48*3600)*1000)
for x in a:
    if x.startswith('--since='):
        h,mi=map(int,x[8:].split(':'));lo=int(datetime.datetime.now().replace(hour=h,minute=mi,second=0).timestamp()*1000)
held=set()
try:held={l.strip() for l in open(d+'/held-paths.txt') if l.strip()}
except Exception:pass
ps=[r[0] for r in m.db.execute('select distinct path from ev where ms>=?',(lo,))]
cnt=collections.Counter();out=[]
def behind(p):
    f=m.R+p
    if p in held:return None,'held'
    C=m.sha(f)
    if not C:return None,'no-file'
    rows=m.db.execute('select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq,hlc',(p,)).fetchall()
    N=rows[-1]
    if N[4]!='put':return None,'last-not-put'
    if N[5]==C:return None,'current'
    if N[3]=='g1-m03':return None,'newest-own-put'
    T,first=m.newest_authored(rows)
    if C not in first:return None,'disk-unknown(local-edit)'
    if T is None or T[5]==C:return None,'no-newer-authored'
    blind=first[C][3] in m.FOUR
    if T[1]<=first[C][1] and not (blind and T[3]=='g1-m03'):return None,'disk-not-older'
    ch=collections.defaultdict(set)
    for sh,r in first.items():
        if r[6]:ch[r[6]].add(sh)
    desc=set();st=[C]
    while st:
        for x in ch.get(st.pop(),()):
            if x not in desc and x!=C:desc.add(x);st.append(x)
    if m.own_skip(p,C,T[5]):return None,'skip-own-bytes'
    if T[5] not in desc and not(T[3]=='g1-m03' and (blind or T[1]>first[C][1])):return None,'unchained-newest(report)'
    return (rows,C,T,first[C],N),'candidate'
def restore(p,C,tg):
    f=m.R+p
    if m.report_only(p):return 'report-only-staffage'
    if m.recent(f):return 'skipped-recent-edit'
    try:dd=open(m.V+'blobs/'+tg[:2]+'/'+tg,'rb').read()
    except Exception:return 'blob-missing'
    if hashlib.sha256(dd).hexdigest()!=tg:return 'blob-corrupt'
    t=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode);open(t,'wb').write(dd);os.chmod(t,mode)
    if m.sha(f)!=C:os.remove(t);return 'edited-during'
    os.replace(t,f);return 'restored'
if __name__=='__main__':
    for p in ps:
        res,why=behind(p)
        if not res:cnt[why]+=1;continue
        rows,C,T,FC,N=res
        st='would-restore'
        if apply:
            st=restore(p,C,T[5])
            if st=='restored':open(m.LOG,'a').write('| gap-stale | `%s` | disk %s older than newest authored (stale re-put by %s) | - | %s | %s | %s | %s |\n'%(p,C[:8],N[3],C[:8],T[5][:12],T[3],m.fmt(T[1])))
        cnt[st]+=1
        if st in('restored','would-restore','report-only-staffage'):out.append((p,N[3],m.fmt(N[1]),C[:8],T[5][:8],T[3],m.fmt(T[1]),st))
    print(len(ps),dict(cnt))
    for o in out:print(*o)
