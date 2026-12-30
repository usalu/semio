"""🛡️ The hub's Cargo workspace against its 14 old norm members. When 🌎️hub/Cargo.toml arrives naming members without a manifest, builds the way back, but only under this rule:
 1. live is exactly the newest text in the journals, and a member it names has no manifest on live;
 2. the last good text is the newest earlier one of the journals (3 days at most) whose members all have a manifest;
 3. seen as a bag of lines, the new text is the last good one plus only OLD NORM LINES: a workspace member or a path dependency below 🧩️compositions/📕️norm/ that is not below its 🧩️extensions/, or is one of the four of 📗️eurocode/🗃️apps/. Not one line of the good text is missing, not one other line is new; the order may differ.
Then stage `hub-without-old-norm-<n>-stage`: one file, text = the last good one byte for byte, base = live. Anything else is somebody's work: no stage, one line that says so. Lands nothing itself.
Usage: python3 -I old-norm-guard.py [--loop=<seconds>] | --test"""
import collections,glob,hashlib,json,os,re,sys,time
P="🌎️hub/Cargo.toml";R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";L=os.path.expanduser("~/.local/share/semio/");sha=lambda b:hashlib.sha256(b).hexdigest()
OLD=re.compile(r'^\s*(?:"(?P<m>[^"]+)",?|semio-hub-norm-[\w-]+ = \{ path = "(?P<d>[^"]+)" \})\s*$')
def old(line):
    x=OLD.match(line);p=x and (x["m"] or x["d"]);return bool(p) and p.startswith("🧩️compositions/📕️norm/") and ("/🧩️extensions/" not in p or re.search(r"/🧩️extensions/📗️eurocode/🗃️apps/[^/]*en199[78]/",p) is not None)
def members(text):
    x=re.search(r"(?ms)^members\s*=\s*\[(.*?)\]",text);return re.findall(r'"([^"]+)"',x[1]) if x else []
bag=lambda t:collections.Counter(l.rstrip() for l in t.split("\n"))
def verdict(new,good,there):
    if all(map(there,members(new))):return "fine"
    if good is None:return "no good text known"
    plus,minus=bag(new)-bag(good),bag(good)-bag(new)
    if minus or not plus or not all(map(old,plus)):return "somebody's work in it"
    return "way back"
def look():
    live=open(R+P,"rb").read();there=lambda m:os.path.exists(R+"🌎️hub/"+m+"/Cargo.toml")
    if all(map(there,members(live.decode()))):return None
    h=[]
    for f in glob.glob(S+"origins/*/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)<time.time()-3*86400:continue
        for l in open(f,encoding="utf8",errors="replace"):
            if '"path":"'+P+'"' in l:
                e=json.loads(l)
                if e["operation"]=="put":h.append((e["hlc"],f.split("/")[-3],e["sha256"]))
    h.sort()
    if not h or h[-1][2]!=sha(live):return f"waits: live {sha(live)[:8]} is not the newest entry"
    good=None
    for _,_,s in reversed(h[:-1]):
        f=f"{S}blobs/{s[:2]}/{s}";b=open(f,"rb").read() if os.path.isfile(f) else b""
        if sha(b)==s and members(b.decode()) and all(map(there,members(b.decode()))):good=b;break
    v=verdict(live.decode(),good.decode() if good else None,there)
    if v!="way back":return f"BROKEN by {h[-1][1]} {h[-1][2][:8]}: {v}, a reader is needed"
    for d in glob.glob(L+"hub-without-old-norm-*-stage/stage.json"):
        if json.load(open(d))["bases"].get(P)==sha(live) and time.time()-os.path.getmtime(d)<3600 and not glob.glob(os.path.dirname(d)+"-rollback-*"):return f"stage stands: {os.path.basename(os.path.dirname(d))}"
    n=max([int(x) for d in glob.glob(L+"hub-without-old-norm-*") for x in re.findall(r"norm-(\d+)-stage",d)] or [0])+1;D=f"{L}hub-without-old-norm-{n}-stage/";os.makedirs(os.path.dirname(D+"tree/"+P),exist_ok=True);open(D+"tree/"+P,"wb").write(good)
    json.dump({"version":1,"id":f"hub-without-old-norm-{n}","lane":"agent","title":f"The hub's Cargo workspace without the old norm members that {h[-1][1]} sent again","after":[],"bases":{P:sha(live)},"deletes":[]},open(D+"stage.part","w"),ensure_ascii=False,indent=1);os.rename(D+"stage.part",D+"stage.json");return f"STAGE hub-without-old-norm-{n}-stage by {h[-1][1]} {h[-1][2][:8]}, good text {sha(good)[:8]}"
def test():
    m=lambda *a:'[workspace]\nmembers = [\n'+"".join(f'    "{x}",\n' for x in a)+']\n[workspace.dependencies]\nserde = "1"\n';N="🧩️compositions/📕️norm/🗃️apps/🌬️din16798/✏️editor/📦️packages/🦀️rust";E="🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🌍️en1997/✏️editor/📦️packages/🦀️rust";X="🧩️compositions/📕️norm/🧩️extensions/📗️energy/🧩️component/📦️packages/🦀️rust";g=m("a","b");there={"a","b","c",X}.__contains__
    dep=g.replace('serde = "1"\n',f'serde = "1"\nsemio-hub-norm-din16798-editor = {{ path = "{N}" }}\n')
    for name,new,want in(("same",g,"fine"),("old member",m("a",N,"b"),"way back"),("eurocode member, other order",m("b",E,"a"),"way back"),("member and dependency",dep.replace('    "b",',f'    "b",\n    "{N}",'),"way back"),("a new member besides",m("a","b","c",N),"somebody's work in it"),("a member is gone",m("a",N),"somebody's work in it"),("a new missing extension",m("a","b",X+"2"),"somebody's work in it"),("another version",m("a",N,"b").replace('"1"','"2"'),"somebody's work in it"),("a missing plain member",m("a","b","d"),"somebody's work in it"),("comment added",m("a",N,"b")+"# note\n","somebody's work in it")):
        got=verdict(new,g,there);assert got==want,(name,got,want)
    b=lambda s:open(glob.glob(f"{S}blobs/{s[:2]}/{s}*")[0]).read();real=lambda x:os.path.exists(R+"🌎️hub/"+x+"/Cargo.toml")
    for s in("5fe4d608","72e4e762"):assert verdict(b(s),b("f2855a86"),real)=="way back",s
    print("12 cases pass, two of them the real texts of today")
if "--test" in sys.argv:test()
else:
    loop=next((float(a[7:]) for a in sys.argv if a.startswith("--loop=")),0);end=time.time()+loop;last=None
    while True:
        r=look()
        if r!=last or not loop:print(time.strftime("%T"),r or "all members have a manifest",flush=True)
        last=r
        if time.time()>=end:break
        time.sleep(15)
