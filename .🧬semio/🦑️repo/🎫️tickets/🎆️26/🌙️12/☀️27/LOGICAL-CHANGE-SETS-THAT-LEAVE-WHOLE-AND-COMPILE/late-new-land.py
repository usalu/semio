"""🚑️ Brings a new file to live that a file on live already names but whose machine has not sent yet, one stage each, by the word of the coordinating session of 31 December 2026, 17:35. ALL of this must hold, each checked here: (1) the naming file on live still names it; (2) it is new on live and no journal knows the path; (3) unchanged on its machine for 15 minutes; (4) read again right before the landing and still the same; (5) the machine sends by itself: not in the closed list, publish ground ok, an own entry in the journals within 30 minutes, and `sync` on at least once within 90 seconds (the flag drops for seconds in every round). Afterwards the machine is asked once whether it kept its own text. The first case that goes wrong stops everything (exit 3) and writes a STOP file that later runs respect. A gap named by the hub itself is followed only where a file brought by this tool names it, back to that machine. Never lands Rust or JSON of the native repo program. Usage: python3 -I late-new-land.py <HH:MM since> [--only=<part of the path>] [--word=<the coordinating session's yes: lands also during a quiet I ordered myself>] [--base-crate: with --word, five quiet minutes instead of fifteen where a base crate stands still for everybody; read twice, a minute apart] [--held="<machine>|<changed file>|<new file>|<name it brings>|<file on live that uses it>"] [--file="<machine>|<naming file>|<new file>"] [--write]"""
import base64,glob,hashlib,json,os,posixpath,re,subprocess,sys,time
import os as _o,subprocess as _s,sys as _y;_s.run([_y.executable,"-I",_o.path.join(_o.path.dirname(_o.path.abspath(__file__)),"../FAST-LANDINGS-AND-TESTS/hub-calm.py"),"wait"],check=True)
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";STOP=T+"🗑️generated/late-new-STOP";QUIET=900
s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
A=L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py";CLOSED={"g1-m02","g1-m03","g1-m06","g1-m08","g1-m11","g1-m12","g1-m17","g1-m19","g1-m20","g1-m22"};NATIVE="🧰️framework/🛍️products/🦑️repo/"
since,write=sys.argv[1],"--write" in sys.argv;only=next((x[7:] for x in sys.argv if x.startswith("--only=")),"");sha=lambda b:hashlib.sha256(b).hexdigest();now=lambda:time.strftime("%T")
word=next((x[7:] for x in sys.argv if x.startswith("--word=")),None);five="--base-crate" in sys.argv and word
if five:QUIET=300
if os.path.exists(STOP) and not (word and "stopped on purpose by change-sets" in open(STOP,encoding="utf8").read()):sys.exit("stopped earlier: "+open(STOP,encoding="utf8").read())
def one(m,p):
    x=(M.read(m,[p],60) or {}).get(p) or {}
    return (base64.b64decode(x["base64"]),x["sha256"],x["mtimeMs"]/1000) if x.get("base64") else None
cases={}
for l in open(T+"🗑️generated/gaps-watch.out",encoding="utf8").read().split("\n"):
    m=re.match(r"(\d\d:\d\d):\d\d GAP (m\d\d|server) \| ([^|]+?):(\d+) \| (.+)$",l)
    if not m or m[1]<since:continue
    t=re.sub(r"^include ","",m[5].strip());f=m[3].strip();d=posixpath.dirname(f)
    if m[2]=="server":
        b=[x.split("/late-new-")[1][:3] for x in glob.glob(H+"late-new-m??-*-stage/tree/"+glob.escape(f))]
        if len(set(b))!=1:continue
    else:b=[m[2]]
    cases[d+"/"+t[4:]+".rs" if t.startswith("mod ") else posixpath.normpath(d+"/"+t)]=("g1-"+b[0],f,t[4:] if t.startswith("mod ") else posixpath.basename(t))
held=next((x[7:] for x in sys.argv if x.startswith("--held=")),None)
def held_ok():
    """✋️ The rule of 19:02: a changed file on the machine names the new one, has waited unsent for 15 minutes (since its text was first seen to differ from this text of live, whatever was changed in it afterwards), and a file on live uses a name only the changed text brings."""
    m,f,q,name,user=held.split("|");x=one(m,f)
    if x is None:return "the changed file is not readable"
    t=x[0].decode("utf8","replace");rel=posixpath.relpath(q,posixpath.dirname(f))
    if '"'+rel+'"' not in t:return "the changed file does not name it"
    live=open(L+f,encoding="utf8").read()
    if sha(live.encode())==x[1]:return "the changed file is on live already"
    W=T+"🗑️generated/late-held-since.json";w=json.load(open(W,encoding="utf8")) if os.path.exists(W) else {};k=m+"|"+f+"|"+sha(live.encode());since=w.setdefault(k,min(time.time(),x[2]));json.dump(w,open(W,"w",encoding="utf8"),ensure_ascii=False)
    if time.time()-since<QUIET:return "the changed file has waited unsent for only %d min"%((time.time()-since)/60)
    word=re.compile(r"\b"+re.escape(name)+r"\b")
    if not re.search(r"(?:fn|struct|enum|trait|type|const|mod)\s+"+re.escape(name)+r"\b",t) or word.search(live):return "the changed text does not bring "+name
    if not word.search(open(L+user,encoding="utf8").read()):return "nothing on live uses "+name
    return None
def sends(m):
    recent=0
    for g in glob.glob(O+m+"/segments/*.jsonl"):
        if time.time()-os.path.getmtime(g)>1800:continue
        for l in open(g,encoding="utf8",errors="replace"):
            h=re.search(r'"hlc":"(\d+)-',l)
            if h and '"put"' in l and '"path":".git/' not in l:recent=max(recent,int(h[1])/1000)
    if time.time()-recent>1800:return "has sent nothing itself for 30 min"
    for _ in range(45):
        try:a=json.load(open(O+m+"/attest.json"))
        except ValueError:a={}
        if a.get("publishGround")!="ok" and a:return "publish ground "+str(a.get("publishGround"))
        if a.get("sync") is True:return None
        time.sleep(2)
    return "sync off for 90 s"
sending={}
named=next((x[7:] for x in sys.argv if x.startswith("--file=")),None)
if named:
    m,f,q=named.split("|");cases={q:(m,f,posixpath.relpath(posixpath.dirname(q),posixpath.dirname(f)) if q.endswith("Cargo.toml") else posixpath.basename(q))}
known=set()
want={p.encode() for p in cases}|({held.split("|")[2].encode()} if held else set())
for g in glob.glob(O+"g1-*/segments/*.jsonl"):
    b=open(g,"rb").read()
    for p in want:
        if b'"path":"'+p+b'"' in b:known.add(p.decode())
if held:
    m,f,q,_,_=held.split("|");w=held_ok()
    if w:print(now(),"NOT",q[-70:],"|",w);sys.exit(1)
    cases={q:(m,f,None)}
for p,(m,f,name) in sorted(cases.items()):
    if only not in p:continue
    why=None
    if os.path.lexists(L+p):continue
    if p.startswith(NATIVE):why="belongs to the repo program"
    elif m in CLOSED:why=m+" is on the closed list"
    elif p in known:why="a journal knows the path"
    elif name is not None and (not os.path.isfile(L+f) or name not in open(L+f,encoding="utf8",errors="replace").read()):why="live no longer names it"
    if not why:
        if m not in sending:sending[m]=sends(m)
        why=sending[m] and m+" "+sending[m]
    x=None if why else one(m,p)
    if not why and x is None:why="not readable on "+m
    if not why and time.time()-x[2]<QUIET:why=f"written {int((time.time()-x[2])/60)} min ago"
    if why:print(now(),"NOT",p[-70:],"|",why,flush=True);continue
    if not write:print(now(),"COULD LAND",m,x[1][:8],len(x[0]),"bytes, quiet for",int((time.time()-x[2])/60),"min |",p[-80:],flush=True);continue
    n="late-new-"+m[3:]+"-"+x[1][:8]+"-stage";S=H+n+"/";os.makedirs(os.path.dirname(S+"tree/"+p),exist_ok=True);open(S+"tree/"+p,"wb").write(x[0])
    json.dump({"version":1,"id":n[:-6],"lane":"agent","title":f"A new file of {m} that live already names, brought before its machine sends it","after":[],"bases":{p:None},"deletes":[],"ownTextsReason":f"{m}: this is its own text, unchanged for 15 minutes"},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    if five:time.sleep(60)
    y=one(m,p)
    if y is None or y[1]!=x[1] or y[2]!=x[2] or os.path.lexists(L+p):print(now(),"NOT",p[-70:],"| changed at the last moment",flush=True);continue
    r=subprocess.run([sys.executable,"-I",A,n,"--write"],cwd=L,capture_output=True,text=True);live=os.path.isfile(L+p) and sha(open(L+p,"rb").read())==x[1];print(now(),"LANDED" if live else "NOT LANDED",m,p[-80:],"" if live else (r.stdout+r.stderr)[-400:],flush=True)
    if not live:continue
    time.sleep(25);z=one(m,p)
    if z is None or z[1]!=x[1] and z[2]<=y[2]:open(STOP,"w",encoding="utf8").write(f"{now()} {m} {p}: its own text is not there any more; secured in {S}");print(now(),"WENT WRONG, all stops",m,p,flush=True);sys.exit(3)
    print(now(),"  its machine","keeps the same text" if z[1]==x[1] else "has a newer text of its own, kept","| time there",time.strftime("%T",time.localtime(z[2])),flush=True)
