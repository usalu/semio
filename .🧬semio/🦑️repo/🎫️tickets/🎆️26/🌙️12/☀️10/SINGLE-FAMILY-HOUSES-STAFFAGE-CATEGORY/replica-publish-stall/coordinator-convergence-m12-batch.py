import sqlite3,datetime,hashlib,os,sys,stat,json,collections
B='/Volumes/semio-store/v1/blobs/';R='/Users/ueli/Documents/semio/'
db=sqlite3.connect('/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite')
t=lambda h,m,s=0:datetime.datetime(2026,12,10,h,m,s).timestamp()*1000
apply='--apply' in sys.argv;c=collections.Counter();rows=[]
for (p,) in db.execute("select distinct path from ev where org='g1-m12' and op='put' and ms between ? and ?",(t(2,39,50),t(2,40,10))).fetchall():
    if p.startswith('.cache/'):continue
    m12=[r for r in db.execute("select ms,sha from ev where path=? and org='g1-m12' and op='put' and ms between ? and ?",(p,t(2,39,50),t(2,40,10)))][-1][1]
    srv=db.execute("select ms,sha from ev where path=? and org='g1-server' and op='put' and ms between ? and ? order by ms,seq",(p,t(2,25),t(2,39,57))).fetchall()
    if not srv or srv[-1][1]==m12:c['same-or-no-server']+=1;continue
    S=srv[-1][1]
    later=db.execute("select count(*) from ev where path=? and op='put' and ms>? and sha not in (?,?)",(p,t(2,40,10),m12,S)).fetchone()[0]
    try:cur=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception:c['missing']+=1;continue
    if cur!=m12:c['local-not-m12-bytes']+=1;continue
    if later:c['other-later-versions(hold)']+=1;rows.append((p,'hold-later',m12,S));continue
    try:d=open(B+S[:2]+'/'+S,'rb').read();assert hashlib.sha256(d).hexdigest()==S
    except Exception:c['blob']+=1;continue
    st='would'
    if apply:
        f=R+p;tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode);open(tmp,'wb').write(d);os.chmod(tmp,mode)
        if hashlib.sha256(open(f,'rb').read()).hexdigest()!=m12:os.remove(tmp);st='changed'
        else:os.replace(tmp,f);st='applied'
    c[st]+=1;rows.append((p,st,m12,S))
print(c);json.dump(rows,open(sys.argv[1],'w'),ensure_ascii=False)
