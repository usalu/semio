"""🏗️ Builds `history-light.sqlite` for watch-light.py: for every path (8 bytes of its hash) every text it ever had in the journals (8 bytes of the digest) with the first time and machine. Reads the journals once, slowly, with pauses, holds nothing; `--until <ms>` and `--out <file>` for a trial. Ends by marking the table whole. To be run only when the hub is calm. Usage: history-build.py [--until ms] [--out file]"""
import glob,hashlib,os,re,sqlite3,sys,time
a=sys.argv;opt=lambda k,d:a[a.index(k)+1] if k in a else d
out=opt('--out',os.path.expanduser('~/.local/share/semio/history-light.sqlite'));until=int(opt('--until','9'*13));O='/Users/Shared/semio-store/v1/origins/'
if os.path.exists(out): sys.exit('exists already: '+out)
d=sqlite3.connect(out,isolation_level=None,timeout=60);d.execute('pragma journal_mode=wal');d.execute('pragma synchronous=off');d.execute('pragma cache_size=-16000');d.execute('create table p(k blob,d blob,t integer,o integer,primary key(k,d)) without rowid')
E1=re.compile(rb'"hlc":"(\d{13})-(\d+)-(g1-[a-z0-9]+)"');P1=re.compile(rb'"path":"((?:[^"\\]|\\.)*)"');D1=re.compile(rb'"sha256":"([0-9a-f]{64})"');N={b'g1-server':0,**{b'g1-m%02d'%i:i for i in range(1,60)}};n=0;t0=time.time()
for g in sorted(glob.glob(O+'*/segments/*.jsonl')):
    if g.split('/')[-1].startswith('._'): continue
    d.execute('begin')
    with open(g,'rb') as h:
        for l in h:
            e,p,s=E1.search(l),P1.search(l),D1.search(l)
            if not(e and p and s) or p[1].startswith(b'.git/') or int(e[1])>until: continue
            n+=1;d.execute('insert into p values(?,?,?,?) on conflict(k,d) do update set o=case when excluded.t<t then excluded.o else o end,t=min(t,excluded.t)',(hashlib.blake2b(p[1],digest_size=8).digest(),bytes.fromhex(s[1].decode())[:8],int(e[1])*10**6+int(e[2]),N.get(e[3],199)))
    d.execute('commit');time.sleep(.2)
d.execute('create table whole(at integer)');print(time.strftime('%T'),n,'entries,',d.execute('select count(*) from p').fetchone()[0],'texts,',round(os.path.getsize(out)/1e6),'MB,',round(time.time()-t0),'s')
