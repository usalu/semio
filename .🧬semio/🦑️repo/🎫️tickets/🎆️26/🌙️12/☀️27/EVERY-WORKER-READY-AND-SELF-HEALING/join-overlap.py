"""🫧 How much of live's own lines (added over the base) stand in the machine's text already, and the lines the machine lacks: per `join` path of an area. Table `overlap(path,live_added,in_own,own_added,in_live,live_removed,also_removed)`. Usage: join-overlap.py <m05> [path part …]"""
import collections,glob,os,sqlite3,sys,time,zlib
m=sys.argv[1];A=sys.argv[2:];R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/blobs/';db=sqlite3.connect(os.path.expanduser(f'~/.local/share/semio/{m}-unsent.sqlite'));db.executescript('drop table if exists overlap;create table overlap(path text primary key,live_added int,in_own int,own_added int,in_live int,live_removed int,also_removed int)');L=lambda b:collections.Counter(x for x in(l.strip().rstrip(',') for l in b.decode(errors='replace').split('\n')) if len(x)>3)
def blob(s): f=S+s[:2]+'/'+s;f=f if os.path.isfile(f) else (glob.glob(f+'*') or [''])[0];return open(f,'rb').read() if f else None
B=collections.Counter();tot=collections.Counter();W=[]
for p,s,b,l in db.execute("select path,sha256,base,live from verdict where verdict='join'").fetchall():
    if A and not any(a in p for a in A): continue
    base=blob(b)
    if base is None: B['no base']+=1;continue
    o=L(zlib.decompress(db.execute('select z from texts where sha256=?',(s,)).fetchone()[0]));v=L(open(R+p,'rb').read());b=L(base);la=v-b;oa=o-b;lr=b-v;or_=b-o;io=sum((la&o).values());il=sum((oa&v).values());ar=sum((lr&or_).values());n=sum(la.values());k=sum(oa.values());r=sum(lr.values())
    db.execute('insert into overlap values(?,?,?,?,?,?,?)',(p,n,io,k,il,r,ar));f=io/n if n else 1.0;B['m05 holds all of live' if f==1 and ar==r else 'nine tenths' if f>=.9 else 'half or more' if f>=.5 else 'some' if f>.1 else 'hardly any']+=1;tot.update(live_added=n,in_own=io,own_added=k,in_live=il,live_removed=r,also_removed=ar);W.append((n-io,p,n,io,k,il))
db.commit();print(time.strftime('%T'),dict(B),dict(tot));W.sort(reverse=True);[print('  ',*w[:1],w[1][-105:],'live added',w[2],'of them in own',w[3],'| own added',w[4],'of them in live',w[5]) for w in W[:12]]
