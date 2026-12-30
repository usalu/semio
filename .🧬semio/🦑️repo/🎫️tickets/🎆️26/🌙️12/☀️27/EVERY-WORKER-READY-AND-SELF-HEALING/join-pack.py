"""🧵 Joins a machine's packed edits with live, in the database: for each `join` verdict of an area git's three-way merge of (live, base, own). Writes table `joined(path,state,sha256,conflicts,live)`, the clean results into `texts`; `contained` when live already has it all. Base from the store's blobs. Windows line ends are turned first where live has none. Usage: join-pack.py <m05> [path part …]"""
import collections,glob,hashlib,os,sqlite3,subprocess,sys,tempfile,time,zlib
m=sys.argv[1];A=sys.argv[2:];R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/blobs/';db=sqlite3.connect(os.path.expanduser(f'~/.local/share/semio/{m}-unsent.sqlite'),timeout=600);db.execute('create table if not exists joined(path text primary key,state text,sha256 text,conflicts int,live text)');T=tempfile.mkdtemp();N=collections.Counter();X=[]
def blob(s):
    for f in(S+s[:2]+'/'+s,):
        if os.path.isfile(f): return open(f,'rb').read()
    f=glob.glob(S+s[:2]+'/'+s+'*');return open(f[0],'rb').read() if f else None
for p,s,b,l in db.execute("select path,sha256,base,live from verdict where verdict='join'").fetchall():
    if A and not any(a in p for a in A): continue
    r=db.execute('select z from texts where sha256=?',(s,)).fetchone();own=zlib.decompress(r[0]) if r else blob(s);base=blob(b);live=open(R+p,'rb').read();lh=hashlib.sha256(live).hexdigest();n=0;out=None
    if base is not None and b'\0' not in own[:8000]+live[:8000] and b'\r\n' in own+base and b'\r\n' not in live: own=own.replace(b'\r\n',b'\n');base=base.replace(b'\r\n',b'\n');N['line ends turned']+=1
    if base is None: st='no base text'
    elif b'\0' in own[:8000]+live[:8000]: st='binary'
    else:
        for k,v in(('l',live),('b',base),('o',own)): open(T+'/'+k,'wb').write(v)
        r=subprocess.run(['git','merge-file','-p','--diff3',T+'/l',T+'/b',T+'/o'],capture_output=True);n=r.returncode;out=r.stdout;st='clean' if n==0 else 'conflict' if n<128 else 'error'
        if n==0 and out==live: st='contained'
        elif n==0 and out==own: st='own holds all'
    h=None
    if out is not None and st in('clean','conflict','own holds all'): h=hashlib.sha256(out).hexdigest();db.execute('insert or ignore into texts values(?,?)',(h,zlib.compress(out,6)))
    db.execute('insert or replace into joined values(?,?,?,?,?)',(p,st,h,n,lh));N[st]+=1
    if st not in('clean','contained','own holds all'): X.append((n,p))
db.commit();print(time.strftime('%T'),m,A,dict(N),flush=True);X.sort(reverse=True);[print('  ',n,p[-130:]) for n,p in X[:40]]
