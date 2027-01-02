#!/usr/bin/env python3
"""🚪️ door-whole-there.py [Mac...] | stage <stage> | test: can a `repo` command start on each Mac with the files that lie there NOW? The trampoline runs from the live tree before every command, so one file of its static imports that has not arrived stops every command there, and no good snapshot helps (lean-builds, 1 January 2027, 12:34). Follows the static imports from the front door's script, each Mac's own texts, and names what is asked for and not there: a file, or a name its file does not show. Of late imports (`await import`) only those with a plain path in the script itself and in the trampoline are followed, since the script loads everything that way. Beside the front door it follows what else runs from the live tree (SERVICES, lean-builds from the hub's processes, 1 January 2027, 12:52): sidecars, warden, healer, MCP front, the root script; a worker may run others. `stage` is the look before a landing: no changed file that every start loads may ask at once for a file or a name the same stage brings, since files arrive on a slow Mac one by one and in no order of ours; exit 1 names them, whatever steps it is cut into. Asks the Macs by reading only; a whole look at one Mac takes up to a minute.
@see land-in-steps.py, macs.py"""
import base64,importlib.util,json,os,re,sys
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import macs
L=os.path.expanduser("~/Documents/semio/");A="🧰️framework/🛍️products/🦑️repo/🔨️modules/";H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
SERVICES=[A+"📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts",A+"📚️library/🏗️build/🚢️fleet-status/🖥️hosts/🛰️sidecar/🟦️.ts",H+"🛡️warden/⌨️main/🟦️.ts",A+"🔋️power/🛰️sidecar.ts",A+"🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs","📜️script.ts","🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🪶️front/🟦️.ts"];ROOT=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts"];LATE={ROOT[0],"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts"}
def imports(path,text,late=LATE):
    """🔗️ (file, names) of every static import and re-export; types are gone at run time. A late import that stands directly in a `try` may be missing (lean-builds' state folder, 1 January 2027, 23:26: a false alarm)."""
    out=[]
    t=re.sub(r"/\*.*?\*/","",text,flags=re.S)
    for kind,names,x in re.findall(r"""(?:^|[;}\n])\s*(?:import|export)\s*(type\b)?\s*(?:[\w$]+\s*,\s*)?(?:\*\s*(?:as\s+[\w$]+)?|\{([^}]*)\}|[\w$]+)?\s*(?:from\s*)?["'](\.\.?/[^"']+)["']""",t):
        if kind:continue
        out.append((os.path.normpath(os.path.join(os.path.dirname(path),x)),[re.split(r"\s+as\s+",y.strip())[0] for y in names.split(",") if y.strip() and not y.strip().startswith("type ")]))
    if path in late:out+=[(os.path.normpath(os.path.join(os.path.dirname(path),x)),[]) for x in re.findall(r'''(?<!try\{\(await )(?<!try\{await )\bimport\(\s*["'](\.\.?/[^"']+)["']''',t)]
    return out
def shows(text,n):return n=="default" or bool(re.search(r"\b"+re.escape(n)+r"\b",text)) or bool(re.search(r"export\s*\*",text))
def walk(read,roots=ROOT+SERVICES):
    """🚶️ read: paths to their texts, None for what is not there. Gives (files seen, what is missing)."""
    have={};todo=list(roots);asked={};bad=[]
    while todo:
        got=read(todo);have.update({p:got.get(p) for p in todo});nxt=set()
        for p in todo:
            if have[p] is None or not p.endswith((".ts",".mjs",".mts",".tsx")):continue
            for q,names in imports(p,have[p]):
                asked.setdefault(q,[]).append((p,names))
                if q not in have:nxt.add(q)
        todo=sorted(nxt)
    for q,by in sorted(asked.items()):
        for p,names in by:
            if have.get(q) is None:bad.append((p,q,"NOT THERE"))
            elif q.endswith((".ts",".mjs",".mts")):bad+=[(p,q,n) for n in names if not shows(have[q],n)]
    return have,bad
def half(new,old,seen):
    """🧩️ new: path to text of the stage; old: path to text on live, None when it is new; seen: the files a start loads. What a changed file of those asks for that only the stage brings."""
    out=[]
    for p,t in new.items():
        if p not in seen or not p.endswith((".ts",".mjs",".mts",".tsx")) or old.get(p) is None:continue
        before={(q,n) for q,ns in imports(p,old[p],ROOT+["📜️script.ts"]) for n in [""]+ns}
        for q,ns in imports(p,t,ROOT+["📜️script.ts"]):
            if q in new and q!=p:out+=[(p,q,n or "the file") for n in [""]+ns if (q,n) not in before and (old.get(q) is None if not n else old.get(q) is not None and not shows(old[q],n))]
    return sorted(set(out))
def stage(name):
    S=os.path.expanduser("~/.local/share/semio/")+name+"/";b=json.load(open(S+"stage.json",encoding="utf8"))["bases"];rd=lambda p:open(p,encoding="utf8").read() if os.path.isfile(p) else None;new={p:rd(S+"tree/"+p) for p in b if p.endswith((".ts",".mjs",".mts",".tsx",".json"))};old={p:rd(L+p) for p in new};seen=walk(lambda ps:{p:rd(L+p) for p in ps})[0];out=half(new,old,seen);hit=[p for p in new if p in seen]
    for p,q,n in out:print("HALF ARRIVED IT STOPS EVERY COMMAND:",p[-80:],"→",q[-80:],"|",n)
    print(f"DOOR: {len(hit)} of {len(b)} files are loaded at every start of a repo command or a service, {len(out)} ask at once for something new of this stage");return 1 if out else 0
def test():
    k=sorted(LATE)[0];assert [p for p,_ in imports(k,'try{(await import("./a.ts")).b();}catch{}\nconst x=await import("./c.ts");try{await import("./d.ts");}catch{}')]==[os.path.normpath(os.path.join(os.path.dirname(k),"c.ts"))]
    assert half({"a.ts":'import {n} from "./b.ts";import {o} from "./b.ts";import "./new.ts"',"b.ts":"export const o=1,n=2","new.ts":"","z.ts":'import "./new.ts"'},{"a.ts":'import {o} from "./b.ts"',"b.ts":"export const o=1","new.ts":None,"z.ts":""},{"a.ts","b.ts"})==[("a.ts","b.ts","n"),("a.ts","new.ts","the file")] and half({"a.ts":'const x=await import("./new.ts")',"new.ts":""},{"a.ts":"","new.ts":None},{"a.ts"})==[]
    f={"a/s.ts":'import {x,type U} from "./b.ts";import type {V} from "./gone.ts"\nimport "../c.ts";const z=await import("./late.ts")',"a/b.ts":"export const y=1","c.ts":'export * from "./d.ts";import p from "./e.json" with {type:"json"}',"e.json":"{}"}
    have,bad=walk(lambda ps:{p:f.get(p) for p in ps},["a/s.ts"]);assert sorted(have)==["a/b.ts","a/s.ts","c.ts","d.ts","e.json"] and bad==[("a/s.ts","a/b.ts","x"),("c.ts","d.ts","NOT THERE")],(have,bad);print("all good")
def main(which):
    s=importlib.util.spec_from_file_location("o",T+"/own-texts.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o);lv=lambda ps:{p:(open(L+p,encoding="utf8").read() if os.path.isfile(L+p) else None) for p in ps};have,bad=walk(lv);print("live:",len(have),"files,",len(bad),"missing",[(p[-40:],q[-40:],n) for p,q,n in bad][:4]);size=lambda p:os.path.getsize(L+p) if os.path.isfile(L+p) else 5000
    for m in which:
        heard=[True]
        def read(ps):
            r=o.every(m,ps,size,o.ask)
            if r is None:heard[0]=False;return {}
            return {p:(base64.b64decode(o.TEXTS[x]).decode("utf8","replace") if x in o.TEXTS else lv([p])[p] if x and x==o.sha(L+p) else None) for p,x in r.items()}
        h,b=walk(read);print("g1-"+m,"NO WHOLE ANSWER" if not heard[0] else f"{len(h)} files, "+("WHOLE" if not b else f"{len(b)} MISSING"),flush=True)
        for p,q,n in b[:6]:print("    ",p[-60:],"→",q[-70:],n)
if __name__=="__main__":test() if sys.argv[1:]==["test"] else sys.exit(stage(sys.argv[2])) if sys.argv[1:2]==["stage"] else main([x.removeprefix("g1-") for x in sys.argv[1:]] or macs.asked())
