#!/usr/bin/env python3
"""🛎️ workspace-bell.py watch <hours> | look | test: a workspace list on live that names a member without a manifest shuts the whole workspace for everybody (1 January 2027, 11:05: 605 members; the ring came after 3.5 minutes, the mend 8 later). Looks every 20 seconds at each Cargo.toml with `[workspace]` that has changed. What is still missing one look later rings into left-behind-rings.log, and the missing manifests alone are laid as a stage, HELD, byte for byte from the Mac that sent the list: that is what Cargo needs to load it, sources may follow. A crate that names no target is looked for at `src/lib.rs` or `src/main.rs` by Cargo, so that file is brought too when live lacks it. Then Cargo is asked over the manifests in a folder of their own, without and with the stage; its answer goes into the same log. IN THE CLEAR CASE it runs the last look itself (clear-new-files.py, which lifts the hold) and writes an entry for the author (coordinating session, 1 January 2027, 11:28): Cargo refuses live because of a member's manifest and loads with the stage, nothing but manifests and the one source Cargo looks for, at most five, all from the one Mac that sent the list, nothing missing there. Everything else stays held and waits for a person's or a chat's look. It lands nothing. `look` names what is missing now and rings nothing.
@see arrivals-complete.py, clear-new-files.py"""
import base64,glob,hashlib,json,os,re,subprocess,sys,tempfile,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");L=os.path.expanduser("~/Documents/semio/");S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/"
def members(text):
    """📋️ The members a workspace names one by one; patterns with a star are Cargo's to fill."""
    w=re.search(r"^\s*\[workspace\]\s*$(.*?)(?=^\s*\[(?!\[)[\w.\"-]+\]\s*$|\Z)",text,re.S|re.M);m=w and re.search(r"^\s*members\s*=\s*\[(.*?)\]",w[1],re.S|re.M)
    return [x for x in re.findall(r'^[^#\n]*?"([^"\n]+)"',re.sub(r",",",\n",m[1]),re.M) if "*" not in x] if m else []
def paths(text):return re.findall(r'^[^#\n]*?\bpath\s*=\s*"([^"]+)"',text,re.M)
def lacks(list_path,read):
    """🕳️ The manifests of members that are not there."""
    d=os.path.dirname(list_path);return sorted({q for m in members(read(list_path) or "") for q in [os.path.normpath(os.path.join(d,m,"Cargo.toml"))] if read(q) is None})
def live(p):
    try:return open(L+p,encoding="utf8").read()
    except OSError:return None
def lists():
    """🗂️ Every Cargo.toml in version control that opens a workspace, tickets left out."""
    n=subprocess.run(["git","--no-optional-locks","ls-files","-z","--","*Cargo.toml"],cwd=L,capture_output=True,text=True).stdout.split("\0");return [p for p in n if p and not p.startswith(".🧬semio/") and re.search(r"^\s*\[workspace\]",live(p) or "",re.M)]
def sender(path):
    """✉️ The Mac whose sending live holds at this path."""
    h=hashlib.sha256(open(L+path,"rb").read()).hexdigest();last=(0,None)
    for f in glob.glob(R+"*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)<time.time()-86400:continue
        for l in open(f,encoding="utf8",errors="replace"):
            if h in l and '"path":"'+path+'"' in l:e=json.loads(l);last=max(last,(int(e["hlc"].split("-")[0]),f.split("/origins/")[1].split("/")[0])) if e.get("sha256")==h else last
    return last[1]
def fetch(mac,ps):
    r=subprocess.run(["repo","fleet","mesh","call",mac,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":ps},ensure_ascii=False).encode(),capture_output=True,timeout=60,cwd=L).stdout.decode();k=r.find("{");out={}
    for x in json.JSONDecoder().raw_decode(r[k:])[0].get("result",{}).get("rows",[]) if k>=0 else []:
        b=base64.b64decode(x.get("base64") or "")
        if x.get("sha256") and hashlib.sha256(b).hexdigest()==x["sha256"]:out[x["path"]]=b
    return out
def lay(mac,missing):
    """🧱️ The missing manifests, and those they name themselves and live lacks, as a held stage. Gives its name and what the Mac does not have."""
    got={};want=list(missing)
    while want:
        new=fetch(mac,want);got.update(new);want=sorted({q for p,b in new.items() for x in paths(b.decode("utf8","replace")) if not re.search(r"\.\w+$",x) for q in [os.path.normpath(os.path.join(os.path.dirname(p),x,"Cargo.toml"))] if live(q) is None and q not in got and q not in missing})
    if not got:return None,sorted(missing)
    for p,b in list(got.items()):
        t=b.decode("utf8","replace");d=os.path.dirname(p)
        if "[package]" in t and not re.search(r"^\s*\[(lib|\[bin\]|\[example\])\]",t,re.M) and not any(live(d+"/"+x) is not None for x in("src/lib.rs","src/main.rs")):got.update(fetch(mac,[d+"/src/lib.rs",d+"/src/main.rs"]))
    n="left-behind-opens-"+time.strftime("%d-%H%M%S");t=S+n+"-stage/"
    subprocess.run([sys.executable,"-I",T+"/held.py","--hold",n,"laid by workspace-bell.py, to be looked at"],capture_output=True)
    for p,b in got.items():os.makedirs(os.path.dirname(t+"tree/"+p),exist_ok=True);open(t+"tree/"+p,"wb").write(b)
    json.dump({"version":1,"id":n,"lane":"agent","title":f"{len(got)} manifests that {mac}'s sync left behind; a workspace list on live names them and cannot be loaded without them","after":[],"deletes":[],"bases":{p:None for p in got}},open(t+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);return n+"-stage",sorted(set(missing)-set(got))
def home(p,t,at):
    """🏠️ The folder of the workspace a crate inherits from, as seen from the crate: what its package names, else the nearest above it that opens one."""
    m=re.search(r'^\s*\[package\][^\[]*?^\s*workspace\s*=\s*"([^"]+)"',t,re.S|re.M)
    if m:return [m[1]]
    if not re.search(r"workspace\s*=\s*true",t) or re.search(r"^\s*\[workspace\]",t,re.M):return []
    d=os.path.dirname(p);up=""
    while d:
        d=os.path.dirname(d);up=up+"../"
        try:
            if re.search(r"^\s*\[workspace\]",open(at(os.path.join(d,"Cargo.toml")),encoding="utf8").read(),re.M):return [up]
        except OSError:pass
    return []
def cargo(list_path,over=None):
    """🦀️ Whether Cargo loads the list, asked over copies of the manifests alone; `over`: the tree of a stage laid over live."""
    at=lambda p:over+p if over and os.path.isfile(over+p) else L+p;c=glob.glob(os.path.expanduser("~/.rustup/toolchains/nightly-*/bin/cargo"))
    if not c:return "no cargo found"
    with tempfile.TemporaryDirectory() as d:
        d=os.path.realpath(d)+"/";want=[list_path];seen=set()
        while want:
            p=want.pop()
            if p in seen or not os.path.isfile(at(p)):continue
            seen.add(p);t=open(at(p),encoding="utf8").read();os.makedirs(os.path.dirname(d+p) or d,exist_ok=True);open(d+p,"w",encoding="utf8").write(t)
            for x in("src/lib.rs","src/main.rs","build.rs"):
                q=os.path.join(os.path.dirname(p),x)
                if os.path.isfile(at(q)):os.makedirs(os.path.dirname(d+q),exist_ok=True);open(d+q,"w").close()
            want+=[os.path.normpath(os.path.join(os.path.dirname(p),x,"Cargo.toml")) for x in (members(t) if p==list_path else [])+home(p,t,at)+[x for x in paths(t) if not re.search(r"\.\w+$",x)]]
        r=subprocess.run([sorted(c)[0],"metadata","--format-version","1","--no-deps","--offline","--manifest-path",d+list_path],capture_output=True,text=True,timeout=60)
        return f"loads, {len(json.loads(r.stdout)['workspace_members'])} members" if r.returncode==0 else "REFUSED: "+" ".join(l.replace(d,"") for l in r.stderr.split("\n") if l.strip() and not l.startswith("warning"))[:900]
def say(line):
    with open(KEPT+"/left-behind-rings.log","a",encoding="utf8") as o:o.write(time.strftime("%Y-%m-%d %H:%M:%S ")+line+"\n")
def clear(names,lost,without,with_):
    """🟢️ Whether the bell may have the last look run by itself: names, the files of the stage."""
    return bool(names) and len(names)<=5 and not lost and all(n.endswith(("/Cargo.toml","/src/lib.rs","/src/main.rs")) for n in names) and without.startswith("REFUSED") and "failed to load manifest for workspace member" in without and with_.startswith("loads, ")
def lift(name):
    """🔎️ The last look for this stage alone; gives whether it lifted the hold, and its last line."""
    x=subprocess.run([sys.executable,"-I",T+"/stage-sum.py",name],capture_output=True,text=True).stdout.split(" ")[0];r=subprocess.run([sys.executable,"-I",T+"/clear-new-files.py",name+"="+x],capture_output=True,text=True);return r.returncode==0,(r.stdout.strip().split("\n") or [""])[-1][:300]
def tell(mac,path,names):
    """✉️ The entry for the author."""
    f=", ".join(n for n in names);at=time.strftime("%H:%M");en=f"{mac}: the workspace list {path} went out, {len(names)} manifests it names stayed on your Mac; we bring them over unchanged, so that the workspace loads for everybody";de=f"{mac}: Die Liste {path} ist hinausgegangen, {len(names)} Manifeste, die sie nennt, blieben auf deinem Mac; wir bringen sie unverändert herüber, damit der Arbeitsbereich für alle lädt"
    r=subprocess.run(["repo","blocker","report","--summary="+en[:480],f"--detail=EN: {en}. Files: {f}. Seen at {at}. Sources these crates name may still be only with you; please send them.\nDE: {de}. Dateien: {f}. Gesehen um {at}. Quelldateien dieser Crates liegen vielleicht noch nur bei dir; bitte sende sie.","--severity=degrading","--category=replica","--suggestion=The sync sends a manifest only together with every manifest it names","--suggestion-kind=process","--scope=local","--language=en"],cwd=L,capture_output=True,text=True,timeout=90);return (r.stdout+r.stderr).strip().split("\n")[0][:200]
def landing(name):
    """🛬️ Whether the landing tool is at this stage right now."""
    return name in subprocess.run(["ps","-axww","-o","args="],capture_output=True,text=True,errors="replace").stdout
def again(path,name,tries,missing,busy=landing,do=None):
    """🔁️ A stage of the bell's own that is not on live two minutes after its lift, mostly since its author has changed the text meanwhile (stdio, 1 January 2027, shut from 15:26 to 15:47): laid anew from the author's text as it is now, up to five times. Gives the new name and the count; the same ones while the landing tool is at it."""
    if busy(name):return name,tries
    if tries>=5:say(f"GIVEN UP AFTER FIVE | {path} | {name} | a person must look");return None,tries
    if do is None:
        v=S+"void-never-land/";os.makedirs(v,exist_ok=True)
        if os.path.isdir(S+name):os.replace(S+name,v+name+"-"+time.strftime("%H%M%S"))
    say(f"NOT ON LIVE AFTER TWO MINUTES, FETCHED ANEW ({tries+1} of 5) | {path} | {name}");return (do or (lambda p,m:ring(p,m,note=lambda *a:"the author knows already")))(path,missing),tries+1
def ring(path,missing,look=lift,note=tell):
    say(f"SHUTS A WORKSPACE | {path} | {len(missing)} members without a manifest: "+", ".join(p[-90:] for p in missing[:4]));mac=sender(path)
    if not mac:return say("NOT LAID | nobody's sending of this list found")
    name,lost=lay(mac,missing);say(f"LAID, HELD | {name} | from {mac}"+(f" | NOT ON THAT MAC: {', '.join(lost[:4])}" if lost else ""))
    if not name:return
    a,b=cargo(path),cargo(path,S+name+"/tree/");say(f"CARGO | live: {a} | with the stage: {b}");files=sorted(json.load(open(S+name+"/stage.json",encoding="utf8"))["bases"])
    if not clear(files,lost,a,b):say(f"WAITS FOR A LOOK | {name} | not the clear case");return None
    ok,why=look(name);say(f"{'CLEARED BY THE BELL' if ok else 'STILL HELD'} | {name} | {why}")
    if ok:say("ENTRY | "+note(mac,path,files))
    return name if ok else None
def main(hours):
    all_=lists();times={};before={};end=time.time()+3600*hours;fresh=time.time()+900;rung={p:set(lacks(p,live)) for p in all_};mine={}
    while time.time()<end:
        for p in all_:
            try:m=os.stat(L+p).st_mtime_ns
            except OSError:continue
            if times.get(p)==m and p not in before:continue
            times[p]=m;now=set(lacks(p,live));rung[p]&=now;new=(now-rung[p])&before.pop(p,set())
            if new:
                rung[p]|=new
                try:
                    n=ring(p,sorted(new))
                    if n:mine[p]=(n,time.time(),0)
                except Exception as e:say(f"COULD NOT BE PREPARED | {p} | {e!r}"[:300])
            if now-rung[p]:before[p]=now-rung[p]
        for p,(n,at,k) in list(mine.items()):
            gone=lacks(p,live)
            if not gone:say(f"OPEN AGAIN | {p} | {(time.time()-at)/60:.0f} minutes after the lift");del mine[p]
            elif time.time()-at>=120:
                try:n2,k2=again(p,n,k,gone)
                except Exception as e:n2,k2=None,k;say(f"COULD NOT BE PREPARED | {p} | {e!r}"[:300])
                if n2:mine[p]=(n2,time.time() if n2!=n else at,k2)
                else:del mine[p]
        if time.time()>fresh:all_=lists();fresh=time.time()+900
        time.sleep(20)
def test():
    global say
    keep,said=say,[];say=said.append;assert again("p","n",0,["m"],lambda n:True)==("n",0) and again("p","n",1,["m"],lambda n:False,lambda p,m:"n2")==("n2",2) and again("p","n",5,["m"],lambda n:False,lambda p,m:"x")==(None,5) and len(said)==2;say=keep
    t='[package]\nname = "x"\n[workspace]\nresolver = "2"\nmembers = [\n    "a/b", "c", # "no"\n    # "gone",\n    "glob/*",\n]\n    [workspace.dependencies.q]\n    path = "q/r"\n[workspace.package]\nkeywords = ["k"]\n';assert members(t)==["a/b","c"],members(t)
    assert paths(t)==["q/r"] and members('[package]\nname="x"\n')==[] and members('[workspace]\nmembers = ["one"]\n')==["one"];f={"w/Cargo.toml":t,"w/c/Cargo.toml":""};assert lacks("w/Cargo.toml",f.get)==["w/a/b/Cargo.toml"];r="REFUSED: error: failed to load manifest for workspace member `x`";assert clear(["a/Cargo.toml"],[],r,"loads, 5 members");assert not any(clear(*x) for x in(([],[],r,"loads, 5"),(["a/Cargo.toml"],["b"],r,"loads, 5"),(["a/x.rs"],[],r,"loads, 5"),(["a/Cargo.toml"],[],"loads, 4","loads, 5"),(["a/Cargo.toml"],[],r,r),(["a/Cargo.toml"],[],"REFUSED: trim-paths","loads, 5"),(["a/Cargo.toml"]*6,[],r,"loads, 5"),(["a/Cargo.toml"],[],"no cargo found","loads, 5")));assert home("a/b/Cargo.toml",'[package]\nname="x"\nworkspace = "../.."\n',lambda q:q)==["../.."] and home("a/b/Cargo.toml",'[package]\nname="x"\n',lambda q:q)==[];print("all good")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test()
    elif a==["look"]:
        x=lists();print(len(x),"workspaces")
        for p in x:
            m=lacks(p,live)
            if m:print(len(m),"missing |",p,"|",m[0][-90:],"|",cargo(p)[:140])
    elif a[:1]==["watch"] and len(a)==2:main(float(a[1]))
    else:print(__doc__)
