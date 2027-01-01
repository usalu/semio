"""🧪️ Tries clear-finished-builds.py on scratch repositories with the real lists of this machine (lsof, hdiutil, mount) and a real small disk image: every rule once, and that nothing outside the four stores ever changes. Usage: clear-finished-builds-test.py"""
import importlib.util,os,pty,re,select,shutil,signal,sqlite3,subprocess,sys,tempfile,time
H=os.path.dirname(os.path.abspath(__file__));P=H+"/clear-finished-builds.py";done=[];OLD=time.time()-7200
def settle(a):
    while "/.cache/b/" in a:os.utime(a,(OLD,OLD));a=os.path.dirname(a)
def put(p,t="x"*5000,old=True):
    os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(t)
    if old:os.utime(p,(OLD,OLD));settle(os.path.dirname(p))
def repo(d):
    r=os.path.realpath(d)+"/semio";put(r+"/src/lib.rs","pub fn a(){}");put(r+"/CLAUDE.md","c");subprocess.run(["git","init","-q",r],check=True);subprocess.run(["git","-C",r,"add","-A"],check=True);b=r+"/.cache/b"
    put(b+"/r/m/u/l/p1/debug/deps/liba.rlib");put(b+"/r/m/u/l/p1/debug/build/x/out/gen.rs");put(b+"/r/m/cargo/home/registry/src/i/c/src/lib.rs");put(b+"/r/m/u/copy/lib.rs","pub fn a(){}");put(b+"/p/m/browser/a.bin");put(b+"/n/m/g.bin");put(b+"/o/m/d.bin");put(b+"/r-stranded-17/keep.rs","mine");put(r+"/.cache/f/lost/17-a/x.rs","mine");put(b+"/d/m/dep.js");return r,b
def tree(r,skip=()):
    o={}
    for a,D,F in os.walk(r):
        for f in F:
            p=os.path.join(a,f)
            if not any(p.startswith(s+"/") for s in skip) and "/.git/" not in p:o[p]=open(p,"rb").read() if not os.path.islink(p) else os.readlink(p)
    return o
def start(r,*a,home=None,env={}):
    m,w=pty.openpty();p=subprocess.Popen([sys.executable,"-I",P,r,*a],stdin=w,stdout=w,stderr=w,env=dict(os.environ,HOME=home or os.path.dirname(r),**env),start_new_session=True,preexec_fn=lambda:signal.signal(signal.SIGINT,signal.SIG_DFL));os.close(w);return p,m
def finish(p,m,answer=None):
    o=b"";t=time.time();sent=False
    while time.time()-t<300:
        if select.select([m],[],[],.2)[0]:
            try:d=os.read(m,65536)
            except OSError:break
            if not d:break
            o+=d
        if answer is not None and not sent and o.endswith(b"> "):os.write(m,answer.encode());sent=True
    p.wait(timeout=60);os.close(m);return p.returncode,o.decode("utf8","replace").replace("\r\n","\n")
def go(r,*a,answer="clear\n",home=None,env={}):return finish(*start(r,*a,home=home,env=env),answer)
def module():
    z=importlib.util.spec_from_file_location("c",P);c=importlib.util.module_from_spec(z);sys.dont_write_bytecode=True;z.loader.exec_module(c);c.LANGUAGE="en";return c
def case(n):done.append(n);print("ok",n,flush=True)
with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR")) as d:
    r,b=repo(d+"/1");A=tree(r);c,o=go(r);assert c==0 and o.count("CAN GO")==4 and "only a look" in o and "nur ein Blick" in o and tree(r)==A,o;case("without --clear it only shows, in both languages")
    c,o=go(r,"--clear",answer="no\n");assert "Nothing was changed" in o and tree(r)==A;c,o=go(r,"--clear",answer="\x04");assert tree(r)==A;c,o=go(r,"--clear","--language=de",answer="clear\n");assert tree(r)==A and "Nichts wurde" in o and "Nothing" not in o;case("any other answer, none, or the other language's word changes nothing")
    c,o=go(r,"--clear");K=tree(r);assert c==0 and not any(os.path.exists(b+"/"+x) for x in "pnor") and K=={k:v for k,v in A.items() if not re.search(r"/\.cache/b/[pnor]/",k)} and not [x for x in os.listdir(b) if x.startswith("cleared")],o;L=[x for x in os.listdir(os.path.dirname(r)) if x.startswith("semio-cleared")];assert len(L)==1 and open(os.path.dirname(r)+"/"+L[0]).read().count("gone")==4;case("clears the four, leaves dependencies, r-stranded, lost and sources byte for byte, writes the list")
    r,b=repo(d+"/2");put(b+"/r/m/u/l/p1/debug/deps/my-idea.rs","fn mine(){}");put(b+"/r/m/u/notes.md","my notes");A=tree(r);c,o=go(r,"--clear");K=tree(r);assert os.path.exists(b+"/r/m/u/l/p1/debug/deps/liba.rlib") and "my-idea.rs" in o and "notes.md" in o and "own work" in o and all(K.get(k)==v for k,v in A.items() if "/b/r/" in k) and not os.path.exists(b+"/p"),o;case("an unsent file inside a build folder: the whole store stays and the file is named")
    r,b=repo(d+"/3");h=open(b+"/r/m/u/l/p1/debug/deps/liba.rlib");c,o=go(r,"--clear");assert os.path.exists(b+"/r/m/u/l") and "in use by" in o and not os.path.exists(b+"/n"),o;h.close();case("a store with an open file stays")
    r,b=repo(d+"/4");s=subprocess.Popen(["/bin/sleep","60"],cwd=b+"/p/m");c,o=go(r,"--clear");s.kill();s.wait();assert os.path.exists(b+"/p/m/browser/a.bin") and "sleep" in o,o;case("a store that is somebody's working folder stays, and the program lives on")
    r,b=repo(d+"/5");put(b+"/n/m/new.bin",old=False);c,o=go(r,"--clear");assert os.path.exists(b+"/n/m/g.bin") and "30 minutes" in o,o;case("written in the last 30 minutes: stays")
    r,b=repo(d+"/6");shutil.move(b+"/p",d+"/6/elsewhere");os.symlink(d+"/6/elsewhere",b+"/p");put(d+"/6/precious/a.bin","gold");os.symlink(d+"/6/precious",b+"/n/m/away");settle(b+"/n/m");c,o=go(r,"--clear");assert os.path.exists(d+"/6/elsewhere/m/browser/a.bin") and os.path.islink(b+"/p") and open(d+"/6/precious/a.bin").read()=="gold" and not os.path.exists(b+"/n"),o;case("links: a linked store stays, a link inside is removed without touching its target")
    r,b=repo(d+"/7");put(b+"/c/aa.sqlite",f"zz native-fixed-image:{b}/r zz");put(b+"/c/aa.queue/t1",old=False);c,o=go(r,"--clear");assert os.path.exists(b+"/r/m/u") and "booked" in o and not os.path.exists(b+"/o"),o
    r,b=repo(d+"/7b");put(b+"/c/aa.sqlite",f"native-fixed-image:{b}/p");h=open(b+"/c/aa.sqlite");c,o=go(r,"--clear");h.close();assert os.path.exists(b+"/p/m") and "booked" in o,o;r,b=repo(d+"/7c");put(b+"/c/bb.sqlite",'xx["semio.cargo.store-lease/v1","%s/r/m/u/l/p1"]yy'%b);put(b+"/c/cc.sqlite",f"native-fixed-image:{b}/nothing");h=open(b+"/c/bb.sqlite");g=open(b+"/c/cc.sqlite");c,o=go(r,"--clear");h.close();g.close();assert os.path.exists(b+"/r/m/u") and "booked" in o and not os.path.exists(b+"/n"),o;case("a live booking or a fresh ticket: stays")
    r,b=repo(d+"/8");subprocess.run(["hdiutil","create","-size","20m","-fs","APFS","-volname","t","-quiet",b+"/p/fixed.dmg"],check=True);os.utime(b+"/p/fixed.dmg",(OLD,OLD));os.makedirs(b+"/p/mnt");subprocess.run(["hdiutil","attach","-quiet","-nobrowse","-mountpoint",b+"/p/mnt",b+"/p/fixed.dmg"],check=True)
    try:c,o=go(r,"--clear");assert os.path.exists(b+"/p/fixed.dmg") and os.path.ismount(b+"/p/mnt") and "attached" in o,o
    finally:subprocess.run(["hdiutil","detach","-quiet",b+"/p/mnt"],check=True)
    case("an attached image stays attached and whole")
    r,b=repo(d+"/9");[put(f"{b}/r/m/u/many/{i//200}/{i}.rlib","y") for i in range(30000)];p,m=start(r,"--clear");q=b""
    while not q.endswith(b"> "):q+=os.read(m,65536)
    os.write(m,b"clear\n");t=time.time()
    while time.time()-t<120 and not [x for x in os.listdir(b) if x.endswith("-rust")]:time.sleep(.002)
    p.send_signal(signal.SIGINT);o=finish(p,m)[1];left=[x for x in os.listdir(b) if x.endswith("-rust")];assert p.returncode==130 and left and not os.path.exists(b+"/r") and "Stopped" in o,(p.returncode,left,o);put(b+"/r/m/u/new-store.rlib",old=False);c,o=go(r,"--clear");assert not [x for x in os.listdir(b) if x.startswith("cleared")] and os.path.exists(b+"/r/m/u/new-store.rlib"),o;case("stopped in the middle: nothing half under the old name, the next start finishes, a new store beside it stays")
    r,b=repo(d+"/10");put(b+"/o/m/closed/x.bin");os.chmod(b+"/o/m/closed",0);c,o=go(r,"--clear");os.chmod(b+"/o/m/closed",0o755);assert os.path.exists(b+"/o/m/closed/x.bin") and "cannot be read" in o,o;case("an unreadable folder: the store stays")
    r,b=repo(d+"/11");put(b+"/p/m/fleet/cache-server/v1/x");c,o=go(r,"--clear");assert os.path.exists(b+"/p/m/fleet/cache-server/v1/x") and os.path.exists(b+"/p/m/browser/a.bin") and "shared cache" in o and not os.path.exists(b+"/r"),o;case("a store with data of the fleet stays whole")
    r,b=repo(d+"/12");k=subprocess.Popen([sys.executable,"-c",f"import os,time\nt=time.time()\nwhile time.time()-t<40:\n for i in range(300):\n  p={b+'/n/m/'!r}+str(i)\n  open(p,'w').close();os.utime(p,({OLD},{OLD}))\n for i in range(300):os.unlink({b+'/n/m/'!r}+str(i))"]);time.sleep(.5);c,o=go(r,"--clear");k.kill();k.wait();assert c==0 and os.path.exists(b+"/n/m/g.bin"),o;case("files that come and go while it looks: the store stays, no crash")
    r,b=repo(d+"/13");q=b+"/r/m/u/sealed/be904f39e2ccf870/";put(q+"m/old.ts","export const old=1;");os.chmod(q+"m/old.ts",0o444);put(q+"sealed.json","{}");A=tree(r);c,o=go(r);assert "CAN GO rust" in o,o;put(q+"m/mine.ts","mine");c,o=go(r,"--clear");assert os.path.exists(q+"m/mine.ts") and os.path.exists(q+"m/old.ts") and "mine.ts" in o and "old.ts" not in o,o;case("sealed copies of the cache may go, a writable file put into one keeps the store")
    r,b=repo(d+"/14");h=d+"/14/home";big=lambda p:(os.makedirs(os.path.dirname(p),exist_ok=True),open(p,"wb").write(os.urandom(1<<20)*120));big(b+"/d/m/big.bin");big(h+"/.l/1bb3/x/big.bin");big(h+"/.l/519b/x/big.bin");big(h+"/.l/abcd/x/big.bin");os.makedirs(d+"/14/copy");[open(h+"/.l/"+k+".checkout","w").write('{"version":1,"root":"%s"}'%v) for k,v in(("1bb3",d+"/14/copy"),("519b",d+"/14/nowhere"))];A=tree(h);c,o=go(r,"--clear",home=h);K=tree(h);assert "ANOTHER COPY of the repository: "+d+"/14/copy" in o and "a copy that is gone: "+d+"/14/nowhere" in o and "folder not known" in o and "ANDEREN KOPIE" in o and "/b/d  (" in o and all(K.get(k)==v for k,v in A.items()) and os.path.exists(b+"/d/m/big.bin") and not os.path.exists(b+"/r"),o;case("shows the other stores and further copies with their folder, takes none of them")
    r,b=repo(d+"/Büro Case");low=d+"/büro case/semio";h=open(b+"/r/m/u/l/p1/debug/deps/liba.rlib")
    for e in({},{"LC_ALL":"C"}):
        for w in(r,low,d+"/Bu\u0308ro Case/semio"):
            assert os.path.isdir(w),w;c,o=go(w,"--clear",answer="no\n",env=e);assert "stays  rust" in o and "in use by" in o,(w,e,o)
    c,o=go(low,"--clear",env={"LC_ALL":"C"});h.close();assert os.path.exists(b+"/r/m/u/l") and not os.path.exists(b+"/n"),o;case("folder typed in other capitals or composed otherwise, umlaut, LC_ALL=C: an open file is still seen")
    r,b=repo(d+"/16");os.makedirs(b+"/c");z=sqlite3.connect(b+"/c/a.sqlite");[z.execute(x) for x in("pragma journal_mode=wal","pragma wal_autocheckpoint=0","create table t(k)")];z.commit();z.execute("insert into t values(?)",("native-fixed-image:"+b+"/r",));z.commit();assert b.encode() not in open(b+"/c/a.sqlite","rb").read();c,o=go(r,"--clear");z.close();assert os.path.exists(b+"/r/m/u") and "booked" in o and not os.path.exists(b+"/n"),o;case("a booking that lies only in the -wal: stays")
    r,b=repo(d+"/17");put(b+"/r/m/u/shut/deep/f.bin");put(d+"/17/out/precious.bin","gold");os.chmod(d+"/17/out",0o555);os.symlink(d+"/17/out",b+"/r/m/u/shut/deep/link");settle(b+"/r/m/u/shut/deep");[os.chmod(b+"/r/m/u/shut"+x,0o555) for x in("/deep","")];c,o=go(r,"--clear");assert not os.path.exists(b+"/r") and not [x for x in os.listdir(b) if x.startswith("cleared")] and os.path.exists(d+"/17/out/precious.bin") and os.stat(d+"/17/out").st_mode&0o777==0o555,o;os.chmod(d+"/17/out",0o755);case("write protected folders go, a linked one outside keeps its content and its protection")
    r,b=repo(d+"/18");M=module();z=b+"/cleared-1-rust";put(z+"/a/x.bin");put(z+"/b/y.bin");real=os.unlink
    def no(p,*a,**k):
        if str(p).endswith("x.bin"):raise PermissionError(1,"no",p)
        return real(p,*a,**k)
    M.os.unlink=no
    try:f=M.remove(z)
    finally:os.unlink=real
    assert f[1]==3 and os.path.exists(z+"/a/x.bin") and not os.path.exists(z+"/b"),f;os.rename(z,b+f"/cleared-{int(time.time())}-rust");z=b+f"/cleared-{int(time.time())-60}-nx";put(z+"/sealed/be904f39e2ccf870/m/old.ts","export const old=1;");os.rename(z,b+f"/cleared-{int(time.time())+60}-nx");y=b+"/cleared-1000-products";put(y+"/mine.md","mine");c,o=go(r,"--clear");left=[x for x in os.listdir(b) if x.startswith("cleared")];assert left==["cleared-1000-products"] and os.path.exists(y+"/mine.md") and "mine.md" in o,(left,o);case("what cannot be deleted stays and the rest goes on; the next start finishes it, but not a text that came later")
    r,b=repo(d+"/19");M=module();W=[];real=os.rename
    def between(x,y):
        if x==b+"/p" and not W:W.append(subprocess.Popen(["/bin/sleep","60"],cwd=b+"/p/m"))
        if x==b+"/n" and len(W)<2:put(b+"/c/dd.sqlite",f"native-fixed-image:{b}/n");W.append(open(b+"/c/dd.sqlite"));W.append(subprocess.Popen(["/bin/sleep","60"],stdin=W[1]))
        real(x,y)
    os.environ["HOME"],home=d+"/19",os.environ["HOME"];M.os.rename=between
    try:
        R=M.Record()
        for n in "pno":q=b+"/"+n;M.clear(r,M.Known(r),R,q,b+f"/cleared-{int(time.time())}-{dict((v,k) for k,v in M.STORES)[n]}",1,M.look(q,M.Known(r))[1])
    finally:os.rename=real;os.environ["HOME"]=home
    assert os.path.exists(b+"/p/m/browser/a.bin") and W[0].poll() is None and os.path.exists(b+"/n/m/g.bin") and not os.path.exists(b+"/o") and open(R.path).read().count("put back")==2;[x.kill() for x in(W[0],W[2])];[x.wait() for x in(W[0],W[2])];case("opened or booked between the last look and the new name: put back, the program lives on")
    r,b=repo(d+"/20");subprocess.run(["hdiutil","create","-size","20m","-type","SPARSEBUNDLE","-fs","APFS","-volname","t","-quiet",b+"/r/m/mine.sparsebundle"],check=True);put(b+"/p/m/x.dmg");[settle(x[0]) for x in os.walk(b+"/r/m/mine.sparsebundle",topdown=False)];[os.utime(os.path.join(x,f),(OLD,OLD)) for x,_,F in os.walk(b+"/r/m/mine.sparsebundle") for f in F];settle(b+"/r/m/mine.sparsebundle");c,o=go(r,"--clear");assert os.path.exists(b+"/r/m/mine.sparsebundle") and os.path.exists(b+"/p/m/x.dmg") and "MiB  "+b+"/r/m/mine.sparsebundle" in o and "x.dmg" in o and "disk images lie in it" in o and not os.path.exists(b+"/n"),o;case("a disk image that is not attached: the store stays, the image is named with its size")
    r,b=repo(d+"/21");v=d+"/21/full";subprocess.run(["hdiutil","create","-size","8m","-fs","HFS+","-volname","f","-quiet",d+"/21/f.dmg"],check=True);os.makedirs(v);subprocess.run(["hdiutil","attach","-quiet","-nobrowse","-mountpoint",v,d+"/21/f.dmg"],check=True)
    try:
        for n in(1<<20,1<<12,1):
            try:
                with open(v+"/fill","ab",0) as f:
                    while 1:f.write(b"x"*n)
            except OSError:pass
        c,o=go(r,"--clear",home=v)
    finally:subprocess.run(["hdiutil","detach","-quiet","-force",v],check=True)
    assert c==0 and not any(os.path.exists(b+"/"+x) for x in "pnor") and "cannot be written" in o and o.count("\tgone")==4,o
    r,b=repo(d+"/22");os.makedirs(d+"/22/h");os.chmod(d+"/22/h",0o555);c,o=go(r,"--clear",home=d+"/22/h");assert c==0 and not os.path.exists(b+"/r") and "cannot be written" in o,o;case("a full disk or a closed home folder: the list is printed, the work goes on")
    r,b=repo(d+"/23");A=tree(r);x=subprocess.run([sys.executable,"-I",P,r,"--clear"],input="clear\n",capture_output=True,text=True,env=dict(os.environ,HOME=d+"/23"));assert x.returncode==0 and tree(r)==A and "only for a person" in x.stdout and "nur für einen Menschen" in x.stdout,x.stdout+x.stderr;m,w=pty.openpty();x=subprocess.run([sys.executable,"-I",P,r,"--clear"],stdin=w,capture_output=True,text=True,env=dict(os.environ,HOME=d+"/23"));os.close(m);os.close(w);assert tree(r)==A and "only for a person" in x.stdout;case("the word through a pipe, or the output elsewhere: only a look")
    r,b=repo(d+"/24");put(b+"/r/m/u/part.step");put(b+"/n/m/locked.bin");os.chflags(b+"/n/m/locked.bin",2);c,o=go(r,"--clear",answer="räumen\n");os.chflags(b+"/n/m/locked.bin",0);assert os.path.exists(b+"/r/m/u/part.step") and "part.step" in o and os.path.exists(b+"/n/m/locked.bin") and "locked.bin" in o and not os.path.exists(b+"/o"),o;case("a drawing, or a file somebody locked: stays and is named; the German word works")
    c,o=go(d+"/10");assert c==2 and "not the repository" in o;c,o=go(r,"--force");assert c==2;case("a wrong folder or an unknown option: nothing")
print("green:",len(done),"cases")
