#!/usr/bin/env python3
"""📡️ receivers-have.py <stage>: before a landing, asks every receiving machine whether it has what the changed files of the stage newly ask for: a file they load for the first time, or one from which they take a name (or a JSON file they load) that their text on live did not take, also when that file lies outside the stage. Types are left out, they are gone when a program runs. Asked anew each time (`who-has.py --ask`), never from an older reading. Exit 0: all have it, or nothing new is asked for; 1: a machine lacks something, it is named; 2: a machine could not be read, or a new file of the stage is asked for that is not on live yet (then the stage needs two landings). NOT seen: names through `import * as`, a changed meaning under an old name, a key asked of a table that was loaded before, Rust. | --test"""
import hashlib,json,os,re,subprocess,sys,tempfile,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");W=os.path.dirname(os.path.abspath(__file__))+"/../EVERY-WORKER-READY-AND-SELF-HEALING/who-has.py"
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import macs
ALL=",".join(macs.to_ask(json.load(open(S+sys.argv[1]+"/stage.json",encoding="utf8"))["bases"]) if len(sys.argv)>1 and os.path.isfile(S+sys.argv[1]+"/stage.json") else macs.asked())
TAKES=re.compile(r"""\b(?:import|export)\b\s*(type\b(?!\s*,|\s*from)\s*)?([^;"']*?)\s*\bfrom\s*["'](\.[^"']+)["']|\bimport\s*\(?\s*["'](\.[^"']+)["']|new URL\(\s*["'](\.[^"']+)["']\s*,\s*import\.meta\.url""")
def asks(path,text):
    got={}
    for m in TAKES.finditer(re.sub(r"\btypeof\s+import\(\s*[\"'][^\"']*[\"']\s*\)","unknown",re.sub(r"/\*.*?\*/","",text,flags=re.S))):
        if m[1]:continue
        to=os.path.normpath(os.path.join(os.path.dirname(path),m[3] or m[4] or m[5]));names={n.split(" as ")[0].strip() for g in re.findall(r"\{([^}]*)\}",m[2] or "") for n in g.split(",") if n.strip() and not n.strip().startswith("type ")}
        got.setdefault(to,set()).update(names)
    return got
LAZY=re.compile(r"""\{([^{}]*)\}\s*=\s*await\s+import\(\s*["'](\.[^"']+)["']\s*\)|\(\s*await\s+import\(\s*["'](\.[^"']+)["']\s*\)\s*\)\s*\.\s*([\w$]+)""")
def lazy(path,text):
    """🦥️ Names taken from a file that is loaded only when a line is reached."""
    got={}
    for m in LAZY.finditer(text):got.setdefault(os.path.normpath(os.path.join(os.path.dirname(path),m[2] or m[3])),set()).update([n.split(":")[0].strip() for n in m[1].split(",") if n.strip()] if m[1] else [m[4]])
    return got
def late(path,text):
    """🕰️ Files a text loads by `require` inside a function that catches: it has an answer of its own while the file is missing (live-is-whole's deletion query, 1 January 2027, 14:10). Said, not demanded; whether the answer is a good one is for the reader."""
    return {os.path.normpath(os.path.join(os.path.dirname(path),x)) for x in re.findall(r"""\btry\s*\{[^{}]*?\brequire\(\s*["'](\.[^"']+)["']\s*\)[^{}]*\}\s*catch""",text)}
def proven(wait,d,now):
    """📜️ The files of `wait` that stay a stop. `orderProven` in the stage.json answers it for named files only: `whose` (the coordinating session's word, beginning with its name), `atMs` of that word, not older than two hours, `reason` with what was run, and `files`, whole paths (door, step 3, 1 January 2027: restart asks late for parts of its own stage and judges each by a mark)."""
    y=d.get("orderProven")
    ok=isinstance(y,dict) and str(y.get("whose","")).startswith("coordinating session") and len(str(y.get("reason","")))>=40 and 0<=now*1000-(y.get("atMs") or 0)<=7200e3
    return [w for w in wait if not ok or w not in (y.get("files") or [])]
def gives(text):
    """🎁️ The names a file exports."""
    return set(re.findall(r"^\s*export\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|class|enum)\s+([\w$]+)",text,re.M))|{n.split(" as ")[-1].strip() for g in re.findall(r"^\s*export\s*\{([^}]*)\}",text,re.M) for n in g.split(",") if n.strip()}
def news(path,old,new):
    a,b=asks(path,old),asks(path,new)
    for g,t in((a,old),(b,new)):
        for to,n in lazy(path,t).items():g.setdefault(to,set()).update(n)
    return {to:sorted(b[to]-a.get(to,set())) for to in b if to not in a or b[to]-a[to]}
SEEN=os.path.expanduser("~/.local/share/semio/receivers-seen.json");HAS,LACKS=1800,300
def due(held,now):
    """⏳️ The machines to ask now: one that had these very texts counts for half an hour, one that lacked something is asked again after five minutes, so the hub is not flooded with mesh calls while a slow machine catches up (worker-readiness, 31 December, 19:18)."""
    return [m for m in ALL.split(",") if m not in held or now-held[m][1]>=(HAS if held[m][0].startswith("ok") else LACKS)]
def direct(m,paths,ask=None):
    """🔦️ A machine the program below has no fresh record of (g1-m01, 1 January 2027) is read file by file; no answer stays no answer."""
    got=(ask or reads)(m,paths)
    if not got:return ""
    lost=[p for p in paths if not got.get(p)];other=[p for p in paths if got.get(p) and got[p]!=hashlib.sha256(open(L+p,"rb").read()).hexdigest()]
    return f"ok  {m} read {time.strftime('%T')} | has: all" if not lost and not other else f"NOT {m} read {time.strftime('%T')} |"+(f" MISSING: {len(lost)}" if lost else "")+(f" OTHER TEXT: {len(other)}" if other else "")
def answers(paths,now=None,ask=None):
    """🧾️ One line per machine for exactly these files with their texts on live, from the last look where it still counts, else asked: the published records first, then the machines one after the other."""
    now=now or time.time();key=hashlib.sha256("\n".join(p+" "+hashlib.sha256(open(L+p,"rb").read()).hexdigest() for p in paths if os.path.isfile(L+p)).encode()).hexdigest()[:24]
    try:book=json.load(open(SEEN,encoding="utf8"))
    except (OSError,ValueError):book={}
    held=book.get(key,{});late=due(held,now)
    def row(m,flags):
        out=(ask or (lambda a:subprocess.run([sys.executable,"-I",W,*a],cwd=L,capture_output=True,text=True).stdout))([*flags,"--only",m,*paths]);return {x[1]:x[0] for x in re.findall(r"^((?:ok|NOT|\S+) +(m\d\d) .*)$",out,re.M)}
    if late:
        got=row(",".join(late),[])
        for m in late:
            l=got.get(m,"")
            if not l.startswith("ok"):l=row(m,["--ask"]).get(m,"")
            if not l:l=direct(m,paths)
            if l:held[m]=[l,now]
            else:held.pop(m,None)
        book={k:v for k,v in book.items() if any(now-t<HAS for _,t in v.values())};book[key]=held;part=f"{SEEN}.{os.getpid()}";json.dump(book,open(part,"w",encoding="utf8"),ensure_ascii=False);os.replace(part,SEEN)
    return [held[m][0]+("" if m in late else f" | last look {time.strftime('%T',time.localtime(held[m][1]))}") for m in ALL.split(",") if m in held]
def reads(m,paths):
    """📖️ The sums of these files on one machine, read there; nothing when it does not answer."""
    try:r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths},ensure_ascii=False).encode(),capture_output=True,timeout=60,cwd=L).stdout.decode();return {x["path"]:x.get("sha256") for x in json.JSONDecoder().raw_decode(r[r.find("{"):])[0]["result"]["rows"]}
    except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError):return {}
def twin(line,paths,ask=reads):
    """👯️ A machine that lacks nothing and only holds another text passes when each of its texts is live's own or live's without the one empty line at its end (`newest-again.py` put it there, the same program); anything else stays as it was."""
    m=re.match(r"NOT +(m\d\d) ",line)
    if not m or "OTHER TEXT" not in line or "MISSING" in line:return line
    got=ask(m[1],paths)
    for p in paths:
        b=open(L+p,"rb").read();same={hashlib.sha256(b).hexdigest()}|({hashlib.sha256(b[:-1]).hexdigest()} if b.endswith(b"\n\n") else set())
        if got.get(p) not in same:return line
    return f"ok  {m[1]} read {time.strftime('%T')} | has: all, some without the last empty line, the same program"
def bare(text):
    """🦴️ A program without the comments that begin a line: what is left runs."""
    return "\n".join(l.rstrip() for l in re.sub(r"^[ \t]*/\*.*?\*/[ \t]*$","",text,flags=re.S|re.M).split("\n") if l.strip() and not l.lstrip().startswith("//"))
def fetched(m,p,x):
    """📥️ The text with this sum from a machine, kept among its secured texts."""
    import importlib.util as u;f=os.path.dirname(os.path.abspath(__file__))+"/own-texts.py";k=u.spec_from_file_location("own",f);o=u.module_from_spec(k);k.loader.exec_module(o)
    if not o.secure("g1-"+m,p,x):return None
    b=open(S+"own-texts-secured/g1-"+m+"/"+x,"rb").read();return b.decode() if hashlib.sha256(b).hexdigest()==x else None
def reworded(line,paths,ask=reads,fetch=fetched):
    """💬️ A machine that lacks nothing passes too when each other text of it differs from live in comments alone: it loads and does the same (g1-m18's ✂️cut-tolerance.ts held a stage twice for its docstring, 2 January 2027, 09:58)."""
    m=re.match(r"NOT +(m\d\d) ",line)
    if not m or "OTHER TEXT" not in line or "MISSING" in line:return line
    got=ask(m[1],paths)
    for p in paths:
        live=open(L+p,"rb").read();x=got.get(p)
        if x==hashlib.sha256(live).hexdigest():continue
        if not x or not re.search(r"\.[cm]?tsx?$",p):return line
        t=fetch(m[1],p,x)
        if t is None or bare(t)!=bare(live.decode()):return line
    return f"ok  {m[1]} read {time.strftime('%T')} | has: all, some with other comments, the same program"
def test():
    old='import {a,b as c} from "./x.ts";import t from "./t.json";import type {T} from "./k.ts"'
    assert news("d/f.ts",old,old)=={};assert news("d/f.ts",old,old.replace("a,","a,n,"))=={"d/x.ts":["n"]};assert news("d/f.ts",old,old+';import "../y.ts";const z=await import("./z.ts")')=={"y.ts":[],"d/z.ts":[]}
    assert news("d/f.ts",old,old+';import type {U} from "./u.ts";import {type V} from "./x.ts"')=={},"types are gone at run time";assert news("d/f.ts",old,'import {a} from "./x.ts"')=={};assert news("d/f.ts","",'export {q} from "./q.ts"')=={"d/q.ts":["q"]};assert news("d/f.ts",old,old+';import{q}from"./q.ts";import z,{w as v}from"../w.ts";export*from"./e.ts"')=={"d/q.ts":["q"],"w.ts":["w"],"d/e.ts":[]},"without spaces";assert news("d/f.ts",old,old+';import type{U}from"./u.ts"')=={};assert news("d/f.ts",old,old+';import type from "./t.ts"')=={"d/t.ts":[]}
    assert news("d/f.ts",old,old+';function f(){const{q,w:v}=await import("./l.ts")};(await import("./m.ts")).run()')=={"d/l.ts":["q","w"],"d/m.ts":["run"]},"names of files loaded late";assert gives("export async function a(){}\nexport const b=1;\nexport{c as d,e};\nexport type T=1")=={"a","b","d","e"}
    x='import {a} from "./a.ts";const f=()=>{try{return require("./k.ts") as typeof import("./k.ts");}catch(e){throw e;}};const b=await import("./b.ts");const c=require("./c.ts");';assert late("d/x.ts",x)=={"d/k.ts"} and set(asks("d/x.ts",x))=={"d/a.ts","d/b.ts"}
    y={"orderProven":{"whose":"coordinating session, 16:40","atMs":1000_000,"reason":"x"*40,"files":["a"]}};assert proven(["a","b"],y,1001)==["b"] and proven(["a"],y,9000)==["a"] and proven(["a"],{},1001)==["a"] and proven(["a"],{"orderProven":{**y["orderProven"],"whose":"fast-landings"}},1001)==["a"]
    global SEEN,L
    keep=SEEN,L
    with tempfile.TemporaryDirectory() as d:
        SEEN=d+"/seen.json";L=d+"/";open(d+"/a","w").write("1");calls=[];slow={"m18"}
        def ask(a):
            calls.append(a);ms=a[a.index("--only")+1].split(",");return "".join(f"{'NOT' if m in slow else 'ok '} {m} queue 0 {'read' if '--ask' in a else 'record'}\n" for m in ms)
        assert len(answers(["a"],1000,ask))==len(ALL.split(",")) and len(calls)==2 and calls[1][:3]==["--ask","--only","m18"],calls
        calls.clear();assert next(l for l in answers(["a"],1200,ask) if " m18 " in l).startswith("NOT m18") and not calls,"not before five minutes"
        slow.clear();assert all(l.startswith("ok") for l in answers(["a"],1300,ask)) and [c[c.index("--only")+1] for c in calls]==["m18"],calls
        calls.clear();open(d+"/a","w").write("2");answers(["a"],1310,ask);assert calls[0][1].count("m")==len(ALL.split(",")),"another text is asked anew"
    with tempfile.TemporaryDirectory() as d:
        L=d+"/";open(L+"a","wb").write(b"x\n\n");open(L+"b","wb").write(b"y\n");h=lambda b:hashlib.sha256(b).hexdigest();o="NOT m18 queue 9 read | OTHER TEXT: all"
        assert direct("m01",["a"],lambda m,q:{"a":h(b"x\n\n")}).startswith("ok  m01 ") and "MISSING: 1" in direct("m01",["a","b"],lambda m,q:{"a":h(b"x\n\n"),"b":None}) and "OTHER TEXT: 1" in direct("m01",["a"],lambda m,q:{"a":"z"}) and direct("m01",["a"],lambda m,q:{})==""
        assert twin(o,["a","b"],lambda m,q:{"a":h(b"x\n"),"b":h(b"y\n")}).startswith("ok  m18 ");assert twin(o,["a"],lambda m,q:{"a":h(b"x")})==o,"two lines less is another text";assert twin(o,["b"],lambda m,q:{"b":h(b"y")})==o,"only an empty line, not the end of the last one";assert twin(o,["a"],lambda m,q:{})==o,"no answer is no yes";n=o+"; MISSING: 2";assert twin(n,["a"],lambda m,q:{"a":h(b"x\n")})==n
    with tempfile.TemporaryDirectory() as d:
        L=d+"/";A="/** live */\nexport const T = 1;\n";B="/** other\n * words */\n// more\nexport const T = 1;\n";C=B.replace("1","2");open(L+"a.ts","w").write(A);o="NOT m18 queue 9 read | OTHER TEXT: all"
        assert reworded(o,["a.ts"],lambda m,q:{"a.ts":"x"},lambda *a:B).startswith("ok  m18 ") and reworded(o,["a.ts"],lambda m,q:{"a.ts":"x"},lambda *a:C)==o and reworded(o,["a.ts"],lambda m,q:{"a.ts":"x"},lambda *a:None)==o and reworded(o,["a.ts"],lambda m,q:{})==o and bare('const u="/* no */";')=='const u="/* no */";'
    SEEN,L=keep
    print("passes")
def main(s):
    stage=json.load(open(S+s+"/stage.json"));gone=set(stage.get("deletes",[]));b={p:h for p,h in stage["bases"].items() if p not in gone};need={};wait=[];absent=[]
    for p in b:
        if not re.search(r"\.[cm]?[jt]sx?$",p) or "🧪️tests/" in p or re.search(r"\.test\.",p):continue
        new=open(S+s+"/tree/"+p,encoding="utf8").read();old=open(L+p,encoding="utf8").read() if b[p] and os.path.isfile(L+p) else None
        if old is None:continue
        for to in sorted(late(p,new)-late(p,old)):print("LATE, demanded of nobody:",to[-90:],"| asked at the first use by",p[-60:])
        for to,names in news(p,old,new).items():need.setdefault(to,set()).update(names or ["the file"])
    if not need:print("RECEIVERS: nothing new is asked for by a changed file");return 0
    for to in list(need):
        print("asked for:",", ".join(sorted(need[to])),"|",to[-90:])
        if to in b and open(S+s+"/tree/"+to,"rb").read()!=(open(L+to,"rb").read() if os.path.isfile(L+to) else None):
            if b[to] and os.path.isfile(L+to) and "the file" not in need[to] and need[to]<=gives(open(L+to,encoding="utf8").read()):print("  live's text of it gives these names already, so the order of the two files does not matter for loading; its meaning is for the author to judge")
            else:wait.append(to)
        elif not os.path.isfile(L+to):print("NOT A FILE ON LIVE:",to);return 2
        elif re.search(r"\.[cm]?tsx?$",to):
            t=open(L+to,encoding="utf8").read();miss=need[to]-{"the file","default"}-gives(t)
            if miss and not re.search(r"^\s*export\s*\*",t,re.M):absent.append((to,sorted(miss)))
    if absent:
        for to,m in absent:print("NOT ON LIVE YET, another stage must land first:",", ".join(m),"|",to[-90:])
        return 2
    left=proven(wait,json.load(open(S+s+"/stage.json",encoding="utf8")),time.time())
    for w in wait:
        if w not in left:print("ORDER PROVEN, by a named word:",w[-95:])
    wait=left
    if wait:print("TWO LANDINGS: the stage brings this itself and it is not on live yet:",*wait,sep="\n  ");return 2
    out=[reworded(twin(l,sorted(need)),sorted(need)) for l in answers(sorted(need))];print("\n".join(l[:200] for l in out));seen={m for l in out for m in re.findall(r"^\S+ +(m\d\d) ",l)};bad=[l for l in out if not l.startswith("ok")];lost=sorted(set(ALL.split(","))-seen)
    print(macs.said())
    if lost:print("RECEIVERS: not read:",", ".join(lost));return 2
    print("RECEIVERS:",f"all {len(out)} asked have it" if not bad else f"{len(bad)} lack something");return 1 if bad else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
