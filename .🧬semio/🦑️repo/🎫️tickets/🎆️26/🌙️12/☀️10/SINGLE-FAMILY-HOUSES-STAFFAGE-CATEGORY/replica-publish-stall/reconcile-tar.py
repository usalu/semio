import pickle,sys,datetime,sqlite3
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
res=pickle.load(open(sys.argv[1],'rb'))
want={x['path']:x for x in res}
ent={}
for l in open('/Volumes/semio-store/v1/bootstrap/worktree-40fb6652bef03ccf.entries',encoding='utf8',errors='replace'):
    p=l.split('\t',1)[0]
    if p in want:ent[p]=l.rstrip('\n').split('\t')
t=lambda m:datetime.datetime.fromtimestamp(m/1000).strftime('%d %H:%M:%S')
out={}
for p,x in want.items():
    e=ent.get(p)
    rows=db.execute("select ms,org,sha,base from ev where path=? and op='put' order by ms,seq",(p,)).fetchall()
    first={}
    for ms,org,s,b in rows:first.setdefault(s,(t(ms),org[-3:]))
    s=e[1] if e else None
    kind='absent' if not e else 'T' if s==x['T'] else 'desc' if s in x['desc'] else 'C' if s==x['C'] else 'journal-other' if s in first else 'unknown'
    out[p]=(s,kind)
    print(kind,(s or '-')[:8],first.get(s),'| C',x['C'][:8],first.get(x['C']),'T',x['T'][:8],first.get(x['T']),p[-50:])
pickle.dump(out,open(sys.argv[2],'wb'))
