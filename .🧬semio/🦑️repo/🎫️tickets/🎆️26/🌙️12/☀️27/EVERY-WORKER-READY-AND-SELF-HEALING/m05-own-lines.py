"""🏗️ What of live's FEM would go if m05's text wins: for the `join` files below FEM, live's added lines (over the base) that stand nowhere in m05's FEM texts, by author and file; and the files where live's part is by someone other than g1-m14. Writes `m05-fem-lines-lost.json`. Usage: m05-own-lines.py"""
import collections,glob,json,os,sqlite3,time,zlib
R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/blobs/';db=sqlite3.connect(os.path.expanduser('~/.local/share/semio/m05-unsent.sqlite'),timeout=600);F="path like '%🏗️fem%' and path not like '%🎫️tickets%'";L=lambda b:[x for x in(l.strip().rstrip(',') for l in b.decode(errors='replace').split('\n')) if len(x)>3]
def blob(s): f=S+s[:2]+'/'+s;f=f if os.path.isfile(f) else (glob.glob(f+'*') or [''])[0];return open(f,'rb').read() if f else None
ALL=set()
for (s,) in db.execute(f"select sha256 from verdict where {F} and verdict in('join','clean','new')"): ALL|=set(L(zlib.decompress(db.execute('select z from texts where sha256=?',(s,)).fetchone()[0])))
out=[];C=collections.Counter()
for p,b,l in db.execute(f"select path,base,live from verdict where {F} and verdict='join'").fetchall():
    w=db.execute('select authors,last from why where path=?',(p,)).fetchone() or ('?','?');base=blob(b);v=L(open(R+p,'rb').read());z=collections.Counter(v)-collections.Counter(L(base) if base else []);g=[x for x in z if x not in ALL];C['m14 only' if w[0]=='g1-m14' else 'others: '+w[0],'nothing lost' if not g else 'up to 5 lines' if len(g)<=5 else 'more']+=1;out.append((len(g),p,w[0],w[1],g))
out.sort(key=lambda x:-x[0]);json.dump(out,open('m05-fem-lines-lost.json','w'),ensure_ascii=False,indent=0)
print(time.strftime('%T'),len(out),'files, lines of live that m05 has nowhere:',sum(x[0] for x in out));[print('  ',n,*k) for k,n in C.most_common()]
for n,p,a,t,g in out[:16]: print('  ',n,a,t,p[-95:],'|',[x[:90] for x in g[:2]])
