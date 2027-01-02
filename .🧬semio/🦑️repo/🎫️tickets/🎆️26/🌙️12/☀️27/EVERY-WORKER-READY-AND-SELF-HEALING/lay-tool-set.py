"""🧰️ Lays one checked set of tool files into a checkout without `repo`, and can take it back. Needs only macOS' own python3 and no network beyond the archive it is given.
make <checkout> <list of paths> <archive>     on the hub: packs the files, prints the archive's sum
look <archive> <sum> <checkout>               says what would be laid and which own texts would be set aside; writes nothing
lay <archive> <sum> <checkout>                sets aside every file that differs, lays the set, reads everything again; undoes all when anything is wrong
back <folder of set aside texts> <checkout>   puts the texts set aside back, and removes files the set had added, if nobody has changed them since
test
Each file is written beside its place and then renamed, so a reader sees the old or the new one, never half of one. Own texts go to `<checkout>/../semio-set-aside/<time>/`, with `list.json`. Links, paths outside the checkout and an archive with another sum are refused.
DE: Legt einen geprüften Satz Werkzeugdateien ohne `repo` in einen Arbeitsordner und nimmt ihn auf Wunsch zurück. Eigene Texte kommen vorher mit Namen in einen Ordner daneben."""
import hashlib,io,json,os,shutil,sys,tarfile,tempfile,time
digest=lambda b:hashlib.sha256(b).hexdigest()
def say(en,de):print(en+" / "+de,flush=True)
def stop(en,de):raise SystemExit(en+" / "+de)
def body(p):
    """📄️ The bytes of a plain file, None when nothing is there; anything else ends the run."""
    if os.path.islink(p):stop("a link is in the way: "+p,"ein Verweis ist im Weg: "+p)
    if not os.path.lexists(p):return None
    if not os.path.isfile(p):stop("no plain file: "+p,"keine einfache Datei: "+p)
    with open(p,"rb") as h:return h.read()
def write(p,b,mode):
    """✍️ Writes beside the place and renames."""
    os.makedirs(os.path.dirname(p),exist_ok=True);t=p+f".laying-{os.getpid()}"
    with open(t,"wb") as h:h.write(b);h.flush();os.fsync(h.fileno())
    os.chmod(t,mode);os.replace(t,p)
def make(root,names,out):
    """📦️ Packs; the same files give the same archive."""
    with tarfile.open(out,"w",format=tarfile.PAX_FORMAT) as t:
        for n in sorted(set(names)):
            b=body(os.path.join(root,n))
            if b is None:stop("not there: "+n,"fehlt: "+n)
            i=tarfile.TarInfo(n);i.size=len(b);i.mode=0o755 if os.stat(os.path.join(root,n)).st_mode&0o100 else 0o644;t.addfile(i,io.BytesIO(b))
    with open(out,"rb") as h:return digest(h.read())
def load(archive,sum_):
    """🔏️ The files of an archive whose sum is right, as {path: (bytes, mode)}."""
    with open(archive,"rb") as h:b=h.read()
    if digest(b)!=sum_:stop("the archive has another sum, nothing was done","das Archiv hat eine andere Summe, nichts wurde getan")
    S={}
    with tarfile.open(fileobj=io.BytesIO(b)) as t:
        for i in t:
            if not i.isfile() or i.name.startswith("/") or ".." in i.name.split("/"):stop("refused: "+i.name,"verweigert: "+i.name)
            S[i.name]=(t.extractfile(i).read(),i.mode)
    return S
def compare(S,root):
    """⚖️ (files to lay, own texts among them)."""
    if not os.path.isdir(os.path.join(root,".git")):stop("no checkout: "+root,"kein Arbeitsordner: "+root)
    todo={n for n in S if body(os.path.join(root,n))!=S[n][0]};return todo,{n for n in todo if os.path.lexists(os.path.join(root,n))}
def lay(S,root,fail=None):
    """🧱️ Own texts aside and read again, then the set, then all read again; undone when anything is wrong."""
    todo,own=compare(S,root);aside=os.path.join(os.path.dirname(os.path.abspath(root)),"semio-set-aside",time.strftime("%Y-%m-%d-%H%M%S"));os.makedirs(aside);old={}
    for n in sorted(own):
        p=os.path.join(root,n);old[n]=(body(p),os.stat(p).st_mode&0o777,os.stat(p).st_mtime);q=os.path.join(aside,"files",n);write(q,old[n][0],old[n][1]);os.utime(q,(old[n][2],)*2)
        if body(q)!=old[n][0]:stop("could not set aside: "+n,"ließ sich nicht beiseitelegen: "+n)
    write(os.path.join(aside,"list.json"),json.dumps({"set aside":{n:digest(old[n][0]) for n in sorted(own)},"added":sorted(todo-own),"laid":{n:digest(S[n][0]) for n in sorted(todo)}},ensure_ascii=False,indent=1).encode(),0o644)
    try:
        for k,n in enumerate(sorted(todo)):
            if fail==k:raise OSError("trial")
            if body(os.path.join(root,n))!=(old[n][0] if n in old else None):raise OSError("changed meanwhile: "+n)
            write(os.path.join(root,n),*S[n])
        bad=[n for n in S if body(os.path.join(root,n))!=S[n][0]]
        if bad:raise OSError("not as laid: "+bad[0])
    except (OSError,SystemExit) as e:
        k=back(aside,root);stop(f"undone ({e}); {k}",f"zurückgenommen ({e}); {k}")
    return aside,len(todo),len(own)
def back(aside,root):
    """↩️ Puts back what was set aside where the laid text still stands."""
    with open(os.path.join(aside,"list.json"),encoding="utf8") as h:L=json.load(h)
    done=left=0
    for n,s in L["laid"].items():
        p=os.path.join(root,n);b=body(p);q=os.path.join(aside,"files",n)
        if b is None or digest(b)!=s:left+=n not in L["set aside"] and b is not None or n in L["set aside"] and (b is None or digest(b)!=L["set aside"][n]);continue
        if n in L["set aside"]:m=os.stat(q);write(p,body(q),m.st_mode&0o777);os.utime(p,(m.st_mtime,)*2)
        else:os.remove(p)
        done+=1
    return f"{done} back, {left} left as they are"
def test():
    """🧪️ Lays, refuses, undoes, takes back."""
    with tempfile.TemporaryDirectory() as t:
        r,c=t+"/live",t+"/mac/semio";w=lambda root,n,x:(os.makedirs(os.path.dirname(f"{root}/{n}"),exist_ok=True),open(f"{root}/{n}","w",encoding="utf8").write(x));g=lambda n:open(f"{c}/{n}",encoding="utf8").read()
        for n,x in(("🧰️a/x.ts","live x"),("🧰️a/y.ts","live y"),("🧰️a/new.ts","new"),("same","same")):w(r,n,x)
        def mac():shutil.rmtree(t+"/mac",ignore_errors=True);os.makedirs(c+"/.git");w(c,"🧰️a/x.ts","own x");w(c,"🧰️a/y.ts","own y");w(c,"same","same");w(c,"mine","mine")
        names=["🧰️a/x.ts","🧰️a/y.ts","🧰️a/new.ts","same"];s=make(r,names,t+"/a.tar");assert make(r,names,t+"/b.tar")==s;S=load(t+"/a.tar",s)
        def ends(f):
            try:f()
            except SystemExit as e:return str(e)
            raise AssertionError("went through")
        assert "another sum" in ends(lambda:load(t+"/a.tar","0"*64));mac();todo,own=compare(S,c);assert len(todo)==3 and own=={"🧰️a/x.ts","🧰️a/y.ts"} and g("🧰️a/x.ts")=="own x"
        aside,n,k=lay(S,c);assert (n,k)==(3,2) and g("🧰️a/x.ts")=="live x" and g("🧰️a/new.ts")=="new" and g("mine")=="mine" and open(aside+"/files/🧰️a/x.ts").read()=="own x" and compare(S,c)==(set(),set())
        w(c,"🧰️a/y.ts","written since");assert back(aside,c)=="2 back, 1 left as they are" and g("🧰️a/x.ts")=="own x" and g("🧰️a/y.ts")=="written since" and not os.path.exists(c+"/🧰️a/new.ts")
        for k in range(3):mac();assert "undone" in ends(lambda:lay(S,c,k)) and g("🧰️a/x.ts")=="own x" and g("🧰️a/y.ts")=="own y" and not os.path.exists(c+"/🧰️a/new.ts")
        mac();os.remove(c+"/same");os.symlink("mine",c+"/same");assert "link" in ends(lambda:lay(S,c)) and g("🧰️a/x.ts")=="own x"
        with tarfile.open(t+"/evil.tar","w") as h:i=tarfile.TarInfo("../out");i.size=1;h.addfile(i,io.BytesIO(b"x"))
        with open(t+"/evil.tar","rb") as h:z=digest(h.read())
        assert "refused" in ends(lambda:load(t+"/evil.tar",z))
    print("all good")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test()
    elif len(a)==4 and a[0]=="make":
        with open(a[2],encoding="utf8") as h:print(make(a[1],[x for x in h.read().split("\n") if x],a[3]))
    elif len(a)==4 and a[0] in("look","lay"):
        S=load(a[1],a[2]);todo,own=compare(S,a[3]);say(f"{len(S)} files in the set, {len(todo)} to lay, {len(own)} own texts among them",f"{len(S)} Dateien im Satz, {len(todo)} zu legen, darunter {len(own)} eigene Texte");[print("  ",n) for n in sorted(own)]
        if a[0]=="lay" and todo:f,n,k=lay(S,a[3]);say(f"laid {n}; {k} own texts are in {f}",f"{n} gelegt; {k} eigene Texte liegen in {f}")
    elif len(a)==3 and a[0]=="back":print(back(a[1],a[2]))
    else:print(__doc__)
