"""🪜 In which steps a stage has to land so that no machine loads a half of it. The sync does not bring the files of one landing together: a machine with a queue gets changed files before new ones (31 December 2026, 02:21: g1-m10 ran a new gate with the old hold-and-wait and without its words file; 30 December: g1-m02 refused its tools for one missing export).
A file must land AFTER every file of the stage it needs: a new file it loads, or a changed file from which it takes a name, or a changed table (JSON) from which it asks a key, that the text before did not have. And a file from which a name goes must land after every file whose old text still takes it. New files come first, all together: nobody loads them until a changed file asks for them, so their order among themselves does not matter, but what they need of changed files counts for whoever loads them. Then the changed ones in their order; one step may land only when every machine has the one before. More than two steps are a hint to put the new names into a new file. A circle cannot land safely at all and is named.
NOT seen: a name reached through `import * as` or a namespace, a changed meaning under an old name, a new argument that the old text ignores, a changed VALUE in a JSON file, a key that is built from parts or handed on outside the folder of the feature its table belongs to, a new argument that a changed function takes (the type check of the new files alone on live finds that one) (a changed table without a new key asked for is named as "look": its author must say), Rust, and names on machines that hold a version of their own (stage-reach.py warns of those).
Usage, from the root of the repository: landing-steps.py [--json] <stage>... | --test; --json gives one line per stage: steps, why, circle, deletions, look, loose, hints. Exit: 0 one step, 1 more than one, 2 a circle."""
import importlib.util,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("dropped",HERE+"/dropped-names.py");dropped=importlib.util.module_from_spec(s);s.loader.exec_module(dropped)
CODE=re.compile(r"\.[cm]?[jt]sx?$");TEST=re.compile(r"🧪️tests/|\.test\.[cm]?tsx?$")
TAKES=re.compile(r"""\b(?:import|export)\s*(?:type\b\s*)?(?:[\w$]+\s*,?\s*)?(?:\{([^}]*)\}|\*(?:\s+as\s+\w+)?)?\s*(?:from\s*)?["'](\.[^"']+)["']""")
LAZY=re.compile(r"""\(?\s*await\s+import\(\s*["'](\.[^"']+)["']\s*\)\s*\)?\s*(?:\.\s*([\w$]+))?|(?:const|let)\s*\{([^}]*)\}\s*=\s*await\s+import\(\s*["'](\.[^"']+)["']""");LOADS=re.compile(r"""new URL\(\s*["'](\.[^"']+)["']\s*,\s*import\.meta\.url""")
KIND=re.compile(r"^\s*export\s+(?:declare\s+)?(?:type|interface)\s+([\w$]+)",re.M);ERASED=re.compile(r"""\b(?:import|export)\s+type\b[^;"']*?from\s*["'][^"']+["']""");QUOTED=re.compile(r"""(["'`])((?:\.{1,2}/)[^"'`\n$]+)\1""")
def keys(text):
    """🔑 All keys of a table, at every depth; nothing when it cannot be read."""
    try:todo=[json.loads(text)]
    except (TypeError,ValueError):return set()
    got=set()
    while todo:
        v=todo.pop()
        if isinstance(v,dict):got|=set(v);todo+=v.values()
        elif isinstance(v,list):todo+=v
    return got
def bare(text):
    """🧹 A text without its comments, so that a word of a docstring is no use of a key."""
    return re.sub(r"/\*.*?\*/|(?<![:\"'`])//[^\n]*","",text,flags=re.S)
def needs(path,text,old,new):
    """What `path` needs of the other files of the stage: {other: reason}. `old` maps a path to its text before (None: a new file), `new` to its text in the stage."""
    got={};text=ERASED.sub("",text)  # 🫥️ types are gone when a program runs
    def take(spec,names):
        for p in dropped.leads(path,spec):
            if p==path or p not in new or new[p] is None:continue
            if old[p] is None:got.setdefault(p,set()).add("new file")
            elif CODE.search(p):
                fresh=dropped.exported(new[p])-dropped.exported(old[p])-set(KIND.findall(new[p]));want={n.strip().split(" as ")[0].split(":")[0].strip() for n in (names or "").split(",") if not n.strip().startswith("type ")}
                if want&fresh:got.setdefault(p,set()).update("name "+n for n in want&fresh)
            elif old[p]!=new[p]:
                said=keys(new[p])-keys(old[p]);before=old.get(path) or "";asked={k for k in said if re.search(r"(?<![\w$])"+re.escape(k)+r"(?![\w$])",text) and not re.search(r"(?<![\w$])"+re.escape(k)+r"(?![\w$])",before)}
                got.setdefault(p,set()).update("key "+k for k in asked) if asked else got.setdefault(p,set()).add("look: a changed table")
    for names,spec in TAKES.findall(text):take(spec,names)
    for spec,name,names,spec2 in LAZY.findall(text):take(spec or spec2,name or names)
    for spec in LOADS.findall(text):take(spec,"")
    for _,spec in QUOTED.findall(text):  # 📖 a path that is only read (readFile, new URL, a table of paths) loads a new file too
        for p in dropped.leads(path,spec):
            if p!=path and p in new and old[p] is None and new[p] is not None:got.setdefault(p,set()).add("new file")
    for p in new:  # 🏘️ a key handed on as a word: a text of the feature is asked by a function of another file, a field is written into an object that the schema of the feature judges
        if p==path or old[p] is None or new[p] is None or not p.endswith(".json") or not path.startswith(os.path.dirname(os.path.dirname(p))+"/") or not os.path.dirname(os.path.dirname(p)):continue
        said=keys(new[p])-keys(old[p]);now,before=bare(text),bare(old.get(path) or "")
        for k in said:
            whole=r"(?<![\w$.])"+re.escape(k)+r"(?![\w$])" if "." in k else r"(?<![\w$])"+re.escape(k)+r"(?![\w$])"
            if re.search(whole,now) and not re.search(whole,before):got.setdefault(p,set()).add("key "+k)
    return {p:", ".join(sorted(r)) for p,r in got.items()}
def steps(old,new):
    """Returns (list of steps, each path -> why it waits; the paths of a circle)."""
    direct={p:{q:r for q,r in needs(p,t,old,new).items() if not r.startswith("look")} if t is not None and CODE.search(p) else {} for p,t in new.items()};fresh={p for p in new if old[p] is None};want={}
    for p in new:
        if p in fresh:want[p]={};continue
        got=dict(direct[p]);todo=[q for q in got if q in fresh];met=set(todo)
        while todo:
            for q,why in direct[todo.pop()].items():
                if q in fresh:
                    if q not in met:met.add(q);todo.append(q)
                elif q!=p:got.setdefault(q,why+", through a new file")
        want[p]=got
    for p in new:  # 🕳️ a name that goes: whoever still takes it by its old text has to change first
        if p in fresh or old[p] is None or not CODE.search(p):continue
        for q,why in needs(p,old[p],{x:(new[x] or "") if x not in fresh else None for x in new},{x:old[x] for x in new}).items():
            if q!=p and q not in fresh and why.startswith("name "):want[q][p]="its old text still takes "+why
    done=set();out=[]
    named=any(os.path.basename(os.path.dirname(f)) not in ("",".") and os.path.basename(os.path.dirname(f)) in bare(new[p]) for f in fresh for p in new if p not in fresh and new[p] and CODE.search(p))
    if fresh and len(fresh)<len(new) and (named or any(want.values())):out.append({p:{} for p in fresh});done|=fresh
    while len(done)<len(new):
        now={p for p in new if p not in done and set(want[p])<=done}
        if not now:return out,sorted(set(new)-done)
        out.append({p:want[p] for p in now});done|=now
    return out,[]
AS_JSON="--json" in sys.argv
def main():
    worst=0
    for name in [a for a in sys.argv[1:] if a!="--json"]:
        S=os.path.expanduser("~/.local/share/semio/")+name.rstrip("/").split("/")[-1];m=json.load(open(S+"/stage.json"));gone=set(m.get("deletes") or [])
        read=lambda f:open(f,encoding="utf8",errors="replace").read() if os.path.isfile(f) else None
        paths=[p for p in m["bases"] if not TEST.search(p) and p not in gone];new={p:read(f"{S}/tree/{p}") for p in paths};old={p:None if m["bases"][p] is None else read(p) for p in paths}
        new={p:t for p,t in new.items() if t!=old[p]};out,circle=steps({p:old[p] for p in new},new)
        looks=[(p,q) for p,t in new.items() if t and CODE.search(p) for q,r in needs(p,t,old,new).items() if r.startswith("look")]
        loose=[p for p in new if old[p] is None and not any(p in needs(q,t,old,new) for q,t in new.items() if t and q!=p and CODE.search(q))]
        hints=[(q,p) for p in loose for q,t in new.items() if t and q!=p and old[q] is not None and CODE.search(q) and os.path.basename(os.path.dirname(p)) in t]
        if AS_JSON:
            print(json.dumps({"stage":name,"steps":[sorted(s) for s in out],"why":{p:w for s in out for p,w in s.items() if w},"circle":circle,"deletions":sorted(gone),"look":looks,"loose":sorted(loose),"hints":hints},ensure_ascii=False));worst=max(worst,2 if circle else 1 if len(out)>1 else 0);continue
        print(f"{name}: {len(new)} program files (tests left out) in {len(out)} step(s)"+(f", {len(gone)} deletions: after everything else" if gone else ""))
        for i,s in enumerate(out,1):
            print(f"  step {i}: {len(s)} files")
            for p,why in sorted(s.items()):print("     ",p[-92:]+("  <- "+"; ".join(f"{q[-50:]} ({r})" for q,r in why.items()) if why else ""))
        for p in circle:print("  CIRCLE",p[-100:])
        for p,q in looks:print("  look:",p[-60:],"reads the changed",q[-60:])
        for p in sorted(loose):print("  no program of the stage names the new file",p[-90:])
        for q,p in hints:print("  look:",q[-60:],"names only the folder of",p[-60:])
        worst=max(worst,2 if circle else 1 if len(out)>1 else 0)
    sys.exit(worst)
def test():
    old={"m/gate.ts":'import {a} from "./hold.ts"',"m/hold.ts":"export const a=1;","m/w.json":None,"m/x.ts":None,"m/alone.ts":"1"}
    new={"m/gate.ts":'import {a,b} from "./hold.ts"',"m/hold.ts":'import w from "./w.json" with {type:"json"};\nexport const a=1;\nexport const b=2;',"m/w.json":"{}","m/x.ts":"export const x=1;","m/alone.ts":'const {x}=await import("./x.ts");'}
    out,circle=steps(old,new);assert not circle and [set(s) for s in out]==[{"m/w.json","m/x.ts"},{"m/hold.ts","m/alone.ts"},{"m/gate.ts"}],out
    through=steps({"n.ts":None,"h.ts":"","u.ts":""},{"n.ts":'import{k}from"./h.ts";export const q=1;',"h.ts":"export const k=1;","u.ts":'import{q}from"./n.ts";'})[0];assert [set(s) for s in through]==[{"n.ts"},{"h.ts"},{"u.ts"}],through
    assert steps({"a.ts":"","b.ts":""},{"a.ts":'import {y} from "./b.ts";\nexport const z=1;',"b.ts":'import {z} from "./a.ts";\nexport const y=1;'})[1]==["a.ts","b.ts"]
    assert len(steps({"a.ts":"","b.ts":""},{"a.ts":"export type T=1;export interface U{}\nexport type V=1;","b.ts":'import {type T} from "./a.ts";import type {V} from "./a.ts";'})[0])==1
    h={"f/adv.ts":"1","f/📖️texts/t.json":'{"wait.old":1}',"f/beat/b.ts":None,"g/far.ts":"1"};w=steps(h,{"f/adv.ts":'import {e} from "./beat/b.ts";',"f/📖️texts/t.json":'{"wait.old":1,"wait.stalled":2}',"f/beat/b.ts":'export const e=()=>say("wait.stalled");',"g/far.ts":'say("wait.stalled")'})[0];assert [set(s) for s in w]==[{"f/beat/b.ts"},{"f/📖️texts/t.json","g/far.ts"},{"f/adv.ts"}],w
    assert len(steps({"f/a.ts":"1","f/s/t.json":"{}"},{"f/a.ts":"/** asked */ 1;","f/s/t.json":'{"asked":1}'})[0])==1
    assert len(steps({"n/w.ts":None,"a.ts":"1"},{"n/w.ts":"export const w=1;","a.ts":"2"})[0])==1  # 🧺 a bundle of files that have nothing to do with each other
    assert len(steps({"g/late/w.ts":None,"a.ts":"1"},{"g/late/w.ts":"export const w=1;","a.ts":'import(join(root,"late","w.ts"))'})[0])==2
    k={"a.ts":'import p from "./p.json" with {type:"json"};p.old',"p.json":'{"wait":{"old":1}}'};assert [set(s) for s in steps(k,{"a.ts":k["a.ts"]+";p.wait.fresh","p.json":'{"wait":{"old":1,"fresh":2}}'})[0]]==[{"p.json"},{"a.ts"}] and len(steps(k,{"a.ts":k["a.ts"]+";1","p.json":'{"wait":{"old":3}}'})[0])==1
    assert [set(s) for s in steps({"a/x.ts":"","n/w.json":None},{"a/x.ts":'readFileSync(join(here,"../n/w.json"))',"n/w.json":"{}"})[0]]==[{"n/w.json"},{"a/x.ts"}]
    assert [set(s) for s in steps({"a.ts":"export const gone=1;","b.ts":'import {gone} from "./a.ts";'},{"a.ts":"export const kept=1;","b.ts":"1"})[0]]==[{"b.ts"},{"a.ts"}]
    assert len(steps({"a.ts":"export const y=1;","b.ts":""},{"a.ts":"export const y=2;","b.ts":'import {y} from "./a.ts";'})[0])==1;print("passes")
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else main()
