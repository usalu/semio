import sqlite3,datetime,pickle,sys,collections
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
def ms(h,m,s):return int(datetime.datetime(2026,12,10,h,m,s).timestamp()*1000)
lo,hi=ms(17,55,58),ms(17,57,1)
rows=db.execute("select hlc,path,ms,seq,org,op,sha,base from ev where org='g1-m03' and ms>=? and ms<? and op='put'",(lo-1000,hi)).fetchall()
print(len(rows))
res=[]
for hlc,p,m,sq,org,op,sha,base in rows:
    prev=db.execute("select hlc,ms,seq,org,op,sha,base from ev where path=? and (ms<? or (ms=? and seq<?)) order by ms,seq",(p,m,m,sq)).fetchall()
    if not prev: continue
    cur=[r for r in prev][-1]
    if cur[3]=='g1-m03' and False:continue
    res.append((hlc,p,sha,base,cur,prev))
bad=[]
for hlc,p,sha,base,cur,prev in res:
    if cur[4]!='put' : continue
    if base==cur[5] or sha==cur[5]: continue
    bad.append((hlc,p,sha,base,cur,prev))
print(len(bad))
pickle.dump(bad,open(sys.argv[1],'wb'))
c=collections.Counter(b[4][3] for b in bad);print(c)
