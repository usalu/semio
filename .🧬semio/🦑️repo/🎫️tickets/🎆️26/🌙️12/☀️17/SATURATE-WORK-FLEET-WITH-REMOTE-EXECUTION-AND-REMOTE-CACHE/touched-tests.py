"""🎯️ Which tests a stage touches: every TypeScript test of live or of the stage that reaches a changed file, not only the tests the stage brings along (30 December 2026: a live test that evaluates a changed function's source was red and in nobody's list).
BY PATH, these must run: a relative or root path in any string (import, import(), new URL, readFileSync), a package name of ours, the end of a path of two parts or more that leads to one file only, a bare file name that at most three files of live bear; further through files that re-export (who comes through them counts only when it says one of the names) and through helpers and tables below 🧪️tests; and a test that says an exported name which no other file of live exports.
BY NAME ONLY, a hint: a test that says an exported name of ten letters or more which other files export too.
NOT found: a test that reaches the change only through another program file, a path put together from single parts, tests in other languages.
Usage, from the root of the repository: touched-tests.py <stage> [--paths | --ran <file with one path per line>] | --test. The search runs once per sum of the stage and is kept in ~/.local/share/semio/touched/<sum>.json (a test that came to live afterwards is not in it: --anew). --ran adds the paths to those that ran for this sum and says what is still missing; exit 1 when something is."""
import fcntl,glob,importlib.util,json,os,re,subprocess,sys,time
HERE=os.path.dirname(os.path.abspath(__file__))
def load(path,name):
    s=importlib.util.spec_from_file_location(name,path);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
dropped=load(HERE+"/dropped-names.py","dropped")
STRING=re.compile(r"""["'`]([^"'`\n]{2,400})["'`]""")
RUNS=re.compile(r"""from\s*["'](?:bun:test|node:test)["']""")
BELOW="🧪️tests/"
def specs(user,text,packages):
    """What the strings of a file lead to, read once: whole paths, and ends of paths of two parts or more."""
    whole,tails=set(packages(text)),set()
    for spec in set(STRING.findall(text)):
        plain=dropped.plain(spec)
        if plain.startswith("."):whole|=dropped.leads(user,plain)
        elif " " not in plain and ("/" in plain or "." in plain):tails.add(plain.lstrip("/"))
    return whole,tails
OWN=re.compile(r"^\s*export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum)\s+([A-Za-z_$][\w$]*)",re.M)
def telling(name):
    """A name that says itself where it comes from; a short plain word such as `depth` stands in a thousand files, and who imports it is found by the path."""
    return len(name)>=10 and bool(re.search(r"[a-z][A-Z]|_|V\d+$",name))
def ends(paths,everywhere):
    """Ends of the paths, two parts or more, that lead to one file only in the whole repository; and a file's own name when at most three files bear it (`🏗️build-surface.json`, given in parts to a reader; never `🟦️.ts`)."""
    table={}
    for p in paths:
        parts=p.split("/")
        for k in range(len(parts)):table.setdefault("/".join(parts[k:]),set()).add(p)
    return {x:q for x,q in table.items() if everywhere.get(x,0)<=(1 if "/" in x else 3)}
def search(changed,texts,read,packages=lambda t:[],files=(),exporters={}):
    """`changed`: path -> texts (old, new; None when there is none). `texts`: every candidate path. `exporters`: name -> files of live that export it. Returns test path -> set of reasons; a reason is `path …`, `only here …` (a name nobody else exports) or `name …`."""
    names={}
    for p,both in changed.items():
        if re.search(r"\.(ts|tsx|mts)$",p) and BELOW not in p:
            for n in filter(telling,set().union(*(OWN.findall(t) for t in both if t))):names.setdefault(n,set()).add(p)
    word=re.compile(r"(?<![\w$])("+"|".join(map(re.escape,sorted(names,key=len,reverse=True)))+r")(?![\w$])") if names else None
    known={u:read(u) or "" for u in texts};paths=set(changed);through=set();found={};leading={u:specs(u,x,packages) for u,x in known.items()}
    doors={u:{q for s in re.findall(r"""export\s+(?:type\s+)?(?:\*(?:\s+as\s+\w+)?|\{[^}]*\})\s*from\s*["']([^"']+)["']""",x) for q in dropped.leads(u,s)} for u,x in known.items() if "export" in x}
    said=set().union(*(set(OWN.findall(t))|dropped.exported(t) for q,both in changed.items() if re.search(r"\.(ts|tsx|mts)$",q) for t in both if t));says={}
    def uses(u):
        """Through a door that re-exports, only who says one of the names reaches the change."""
        if u not in says:says[u]=not said.isdisjoint(re.findall(r"[A-Za-z_$][\w$]*",known[u]))
        return says[u]
    wanted={x for _,tails in leading.values() for x in tails};everywhere={}
    for f in set(files)|set(changed):
        parts=f.split("/")
        for k in range(len(parts)):
            x="/".join(parts[k:])
            if x in wanted:everywhere[x]=everywhere.get(x,0)+1
    for _ in range(6):
        table=ends(paths,everywhere);more=set()
        for user,(whole,tails) in leading.items():
            got=((whole&paths)|set().union(*(table[x] for x in tails if x in table)))-{user}
            if got<=through and user not in doors and not uses(user) or got<=through and user in doors and not (got&doors[user]) and not uses(user):continue
            if got:
                found.setdefault(user,set()).update("path "+p for p in got)
                if got&doors.get(user,set()):more.add(user);through.add(user)
                elif BELOW in user:more.add(user)
        if more<=paths:break
        paths=paths|more
    for user,text in known.items():
        if word and user not in changed:
            for n in set(word.findall(text)):
                found.setdefault(user,set()).add(("name " if set(exporters.get(n,()))-names[n] else "only here ")+n)
    return {u:r for u,r in found.items() if RUNS.search(known[u])}|{p:{"changed itself"} for p in changed if p in known and RUNS.search(known[p])}
def once():
    """🚶 One walk over all sources, because opening 42,000 files costs 22 s of the system each time: tests and files that re-export anywhere, and what exports below 🧪️tests."""
    run=subprocess.run(["rg","-o","-N","-H","-0","--no-heading","--no-messages","-j4","-tts","-g","!node_modules","-g","!🗑️generated","-e",r"from\s*.(bun|node):test|^\s*export\s+(type\s+)?(\*|\{[^}]*\})(\s+as\s+\w+)?\s*from|^\s*export\s+(declare\s+|default\s+|abstract\s+|async\s+)*(function\*?|const|let|var|class|type|interface|enum)\s+[A-Za-z_$][\w$]*","--",*(r for r in dropped.ROOTS if os.path.isdir(r))],capture_output=True,text=True)
    if run.returncode>1:raise SystemExit("rg failed: "+run.stderr[:200])
    candidates,exporters=set(),{}
    for p,m in (l.split("\0",1) for l in run.stdout.split("\n") if "\0" in l):
        own=OWN.match(m)
        if own:exporters.setdefault(own[1],set()).add(p)
        if not own or BELOW in p:candidates.add(p)
    return candidates,exporters
PLACE=os.path.expanduser("~/.local/share/semio/touched/")
def walked(minutes=20):
    """🤝 The walk over all sources and the list of all files, shared by the searches of the last twenty minutes; the caller holds the lock."""
    path=PLACE+"walk.json"
    try:
        if time.time()-os.stat(path).st_mtime<minutes*60:
            d=json.load(open(path,encoding="utf8"));return set(d["candidates"]),{n:set(x) for n,x in d["exporters"].items()},d["files"]
    except (OSError,ValueError,KeyError):pass
    candidates,exporters=once();files=subprocess.run(["rg","--files","--no-messages","-g","!node_modules","-g","!🗑️generated","--",*(x for x in dropped.ROOTS if os.path.isdir(x))],capture_output=True,text=True).stdout.split("\n")
    with open(path+".new","w",encoding="utf8") as f:json.dump({"candidates":sorted(candidates),"exporters":{n:sorted(x) for n,x in exporters.items()},"files":files},f,ensure_ascii=False)
    os.replace(path+".new",path);return candidates,exporters,files
def find(stage):
    m=json.load(open(stage+"/stage.json"));gone=set(m.get("deletes") or []);all_=set(m["bases"])|gone
    text=lambda p:open(p,encoding="utf8",errors="replace").read() if os.path.isfile(p) else None
    base=lambda p:text(f"{stage}/base/{m['bases'].get(p)}") if m["bases"].get(p) else None
    staged=lambda p:None if p in gone else text(f"{stage}/tree/{p}")
    read=lambda p:staged(p) if p in all_ else text(p)
    candidates,exporters,files=walked()
    Names=load(os.path.join(HERE,"../../☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/by_name.py"),"by_name").Names(".")
    return {p:sorted(why) for p,why in search({p:(base(p) or text(p),staged(p)) for p in all_},(candidates|{p for p in all_ if p.endswith(".ts")})-gone,read,Names.named,files,exporters).items()}
def kept(name,anew=False):
    """🗃️ The result for the present sum of the stage, searched for once, whoever asks first."""
    tool=glob.glob(os.path.join(HERE,"../../☀️27/*/stage-sum.py"))[0];out=subprocess.run([sys.executable,"-I",tool,name],capture_output=True,text=True).stdout.split();total=out[0] if out else ""
    if not re.fullmatch("[0-9a-f]{64}",total):raise SystemExit("no sum for "+name)
    place=PLACE;os.makedirs(place,exist_ok=True);path=place+total+".json"
    with open(place+total+".lock","w") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        if anew or not os.path.exists(path):
            one=open(place+"one-at-a-time","w");fcntl.flock(one,fcntl.LOCK_EX)
            if anew and os.path.exists(place+"walk.json"):os.unlink(place+"walk.json")
            rows=find(os.path.expanduser("~/.local/share/semio/")+name)
            with open(path+".new","w",encoding="utf8") as f:json.dump({"stage":name,"tests":rows},f,ensure_ascii=False,indent=1)
            os.replace(path+".new",path)
    return json.load(open(path,encoding="utf8"))["tests"],place+total+".ran"
def main():
    args=[a for a in sys.argv[1:] if not a.startswith("--")];name=args[0].rstrip("/").split("/")[-1]
    rows,ledger=kept(name,"--anew" in sys.argv);must={p for p,why in rows.items() if any(not x.startswith("name ") for x in why)};hints=set(rows)-must
    if "--ran" in sys.argv:
        ran={os.path.normpath(x.strip()) for x in open(sys.argv[sys.argv.index("--ran")+1],encoding="utf8") if x.strip()}
        with open(ledger,"a+",encoding="utf8") as f:
            fcntl.flock(f,fcntl.LOCK_EX);f.write("".join(p+"\n" for p in sorted(ran)));f.flush();f.seek(0);ran|=set(f.read().split("\n"))
        missing=sorted(must-ran);print(f"touched tests: {len(must)} found, {len(must&ran)} of them ran for this sum, {len(missing)} not; {len(hints)} more by name only")
        for p in missing[:12]:print("NOT RUN",p,"|",", ".join(x for x in rows[p] if not x.startswith("name "))[:160])
        sys.exit(1 if missing else 0)
    if "--paths" in sys.argv:print("\n".join(sorted(must)));return
    for p in sorted(must):print(p[-120:],"|",len(rows[p]),"reasons:",", ".join(x if len(x)<60 else x[:5]+x[-54:] for x in rows[p][:4]))
    for p in sorted(hints)[:20]:print("HINT",p[-110:],"|",", ".join(rows[p][:4]))
    print("touched tests:",len(must),"found;",len(hints),"more by name only (not seen: tests that reach the change only through another program file, and tests in other languages)")
def test():
    t='import {test} from "bun:test";\n';a="🧰️framework/a/🟦️.ts"
    files={"🧰️framework/a/🧪️tests/x.test.ts":t+'import {go} from "../🟦️.ts"',"🧰️framework/b/evaluates.test.ts":t+'const s=readFileSync(new URL("../a/🟦️.ts",import.meta.url));pick(s,"inner")',"🧰️framework/b/names.test.ts":t+'expect(body).toContain("goFarAwayV1")',"🧰️framework/b/own-now.test.ts":t+"const now=1;now;depth","🧰️framework/b/hint.test.ts":t+"const sharedByManyV1=1","🧰️framework/b/near.test.ts":t+'expect("goFarAwayV12");depth;read("tests/common.json")',
        "🧰️framework/b/🧪️tests/helper.ts":'export * from "../../a/🟦️.ts"',"🧰️framework/b/🧪️tests/by-helper.test.ts":t+'import {go} from "./helper.ts"',"🧰️framework/c/door.ts":'export {go} from "../a/🟦️.ts"',"🧰️framework/c/by-door.test.ts":t+'import * as all from "./door.ts";all.go',"🧰️framework/c/other-use.test.ts":t+'import {stay} from "./door.ts"',"🧰️framework/c/rooted.test.ts":t+'run("🧰️framework/a/🟦️.ts")',"🧰️framework/c/other.test.ts":t+'import "../b/🟦️.ts"',"🧰️framework/c/tail.test.ts":t+'join(root,"a/🟦️.ts")',"🧰️framework/c/user.ts":'import "../a/🟦️.ts"',"🧰️framework/c/named.test.ts":t+'import "@semio-tech/a"'}
    got=search({a:("export const go=1;function inner(){}","export const go=1;\nexport const goFarAwayV1=2;\nexport const sharedByManyV1=2;\nexport const now=2;\nexport const depth=3;")},files,files.get,lambda text:[a] if "@semio-tech/a" in text else [],[a,"🧰️framework/z/a/other.ts"],{"goFarAwayV1":{a},"sharedByManyV1":{a,"🧰️framework/q.ts"},"now":{a,"🧰️framework/q.ts"}})
    hints={p for p,why in got.items() if all(x.startswith("name ") for x in why)};assert hints=={"🧰️framework/b/hint.test.ts"},hints;got={p:w for p,w in got.items() if p not in hints}
    want={"x","evaluates","names","by-helper","by-door","rooted","named","tail"};assert {p.split("/")[-1].split(".test")[0] for p in got}==want,(want^{p.split('/')[-1].split('.test')[0] for p in got},got)
    own="🧰️framework/m/🖼️assets/🏗️rare-surface.json";by={"🧰️framework/m/🧪️tests/parts.test.ts":t+'read("🔌️m","🖼️assets","🏗️rare-surface.json")'}
    assert set(search({own:("{}","{} ")},by,by.get,files=[own,"x/🏗️rare-surface.json"]))==set(by) and not search({own:("{}","{} ")},by,by.get,files=[own]+[f"{n}/🏗️rare-surface.json" for n in "abc"]),"a rare name counts, a common one does not"
    assert not search({"p/tests/common.json":("{}","{} ")},{"🧰️framework/b/near.test.ts"},files.get,files=["p/tests/common.json","q/tests/common.json"]),"an end that leads to two files must not count"
    poll="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔭️publication-poll/🟦️.ts";own="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🟦️.ts"
    if os.path.isfile(poll):assert any(x=="path "+own for x in search({own:("export function servePublishedMcpStdioV1(){}","")},{poll},lambda p:open(p,encoding="utf8").read())[poll]),"publication-poll must be found by its path"
    print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else main()
