#!/usr/bin/env python3
"""📦️ packed-command.py --stage=<name>[,<name>] [--snapshot=… --loader=… --contents=…] --command=<land|stage> --words="<words>": runs one `repo land …` or `repo stage …` from the PACKED tool, as it would run after a promotion, with the stages' files laid in. A fixed step before every GO of a stage a command loads: packing alone said "promotable" for a tool whose `repo land` and `repo stage` did not even load (1 January). Only words that read or that the command refuses by itself. Moves no pointer; what it writes lies in a temporary folder that is removed.
@see ../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/load-from-packed.py by change-sets, whose way this is"""
import hashlib,json,os,re,shutil,subprocess,sys,tempfile
L="/Users/ueli/Documents/semio/";C=L+".🧬semio/🦑️repo/⚡️cache/implementation/";H=os.path.expanduser("~/.local/share/semio/")
BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
LAND="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts";START="await module.runCapturedBuildSourceV1(args,";sha=lambda b:hashlib.sha256(b).hexdigest()
ASKS=re.compile(r"""(?:\bfrom\s*|\bimport\s*\(?\s*|new URL\(\s*)["'](\.[^"'\n]+)["']""")
def live(p):
    try:return open(L+p,"rb").read()
    except OSError:return None
def laid(tree,held,test=lambda p:"🧪" in p or ".test." in p,live=live):
    """🧩️ The stage's files that belong into the packed copy: those it holds, and new ones that a laid file loads, step by step; what it loads and only live has (a first step that landed after the packing) comes from live, as a promotion takes it; tests stay out. Gives path to text."""
    out={p:b for p,b in tree.items() if p in held};todo=list(out)
    while todo:
        p=todo.pop()
        for s in ASKS.findall(out[p].decode("utf8","replace")):
            q=os.path.normpath(os.path.join(os.path.dirname(p),s))
            if q in out or q in held or test(q):continue
            b=tree[q] if q in tree else live(q)
            if b is not None:out[q]=b;todo.append(q)
    return out
def imports(p,text,old,known):
    """🔗️ The import map of a laid file as the promotion notes it: relative paths it names that the copy holds, and the old entries of packages."""
    rel={s:os.path.normpath(os.path.join(os.path.dirname(p),s)) for s in ASKS.findall(text)}
    return {**{k:v for k,v in (old or {}).items() if not k.startswith(".")},**{s:q for s,q in rel.items() if q in known}}
def noted(p,text,old,known):
    """🧾️ The field `imports` of a row: every row of the packed tool has one, an empty one for what is no program (a new JSON file without it was refused as \"Closed immutable implementation image required\", 1 January 2027, 07:39 to 08:43: the fault was here, not in the stage)."""
    return dict(sorted(imports(p,text,old,known).items())) if re.search(r"\.[cm]?[jt]sx?$",p) else old or {}
def main():
    o=dict(a[2:].split("=",1) for a in sys.argv[1:] if a.startswith("--") and "=" in a);mods=[a for a in sys.argv[1:] if not a.startswith("--")]
    if not mods and "words" not in o:print(__doc__);return 2
    if "snapshot" in o:snap,load,contents=o["snapshot"],o["loader"],o["contents"]
    else:
        K=C+"b5e4440be21acca0/";c=json.load(open(K+"current.json"));snap,load,contents=K+c["digest"]+".json",K+c["loader"]+".loader.js",C+"contents"
    d=tempfile.mkdtemp(prefix="packed-")
    try:
        raw=open(snap,"rb").read();m=json.loads(raw);held={r["path"]:r for r in m["files"]}
        if "stage" in o:
            subprocess.run(["cp","-Rc",contents,d+"/contents"],check=True);contents=d+"/contents";n=0
            tree={os.path.relpath(os.path.join(b,f),H+z+"/tree"):open(os.path.join(b,f),"rb").read() for z in o["stage"].split(",") for b,_,F in os.walk(H+z+"/tree") for f in F};put=laid(tree,held)
            for p in sorted(set(tree)-set(put)):print("nobody in the packed copy loads it, left out:",p[-90:])
            known=set(held)|set(put)
            for p,b in put.items():
                h=sha(b);row=held.get(p)
                if row is None:row={"path":p};m["files"].append(row);held[p]=row;print("new in the packed copy:",p[-90:])
                row.update(sha256=h,size=len(b))
                row["imports"]=noted(p,b.decode("utf8","replace"),row.get("imports"),known)
                os.makedirs(contents+"/"+h[:2],exist_ok=True);q=contents+"/"+h[:2]+"/"+h
                if not os.path.exists(q):open(q,"wb").write(b);os.chmod(q,0o444)
                n+=1
            if n==0:print("the stage changes nothing in the packed copy");return 2
            raw=json.dumps(m,ensure_ascii=False,separators=(",",":")).encode()
        for x in mods:
            if x not in held:print("not in the packed copy:",x);return 2
        s=d+"/"+sha(raw)+".json";open(s,"wb").write(raw);os.chmod(s,0o444);t=open(load,encoding="utf8").read()
        if t.count(START)!=1:print("the loader has another shape than this tool knows");return 2
        words=o.get("words",o.get("land","")).split();F={"land":("⌨️command/🟦️.ts","runLandCliV1"),"stage":("🎭️stage-run/⌨️command/🟦️.ts","runStageCliV1")}[o.get("command","land")];TARGET="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"+F[0];call="" if not words else "console.log('ENDED '+await (await import('semio-source:"+m["root"]+"/"+TARGET+"'))."+F[1]+"(value.root,"+json.dumps(words)+",process.env));"
        names=json.dumps([m["root"]+"/"+x for x in mods],ensure_ascii=False);say="console.log('LOADS '+one.slice(value.root.length+1));"
        t=t.replace(START,("await Promise.all("+names+".map(async one=>{await import('semio-source:'+one);"+say+"}));" if "--together" in sys.argv else "for(const one of "+names+"){await import('semio-source:'+one);"+say+"}")+call+"process.exit(0);"+START)
        l=d+"/"+sha(t.encode())+".loader.js";open(l,"w",encoding="utf8").write(t);os.chmod(l,0o444)
        env={k:os.environ[k] for k in("PATH","HOME","LANG","USER") if k in os.environ}|{"SEMIO_CAPTURED_SOURCE_FILE":s,"SEMIO_CONTENTS_DIRECTORY":os.path.dirname(os.path.abspath(contents)),"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0","TMPDIR":d}
        env|={k:v for k,v in os.environ.items() if k.startswith("SEMIO_FLEET")} if "land" in o or "words" in o else {}
        r=subprocess.run([BUN,l,sha(raw)],cwd=L,env=env,capture_output=True,text=True,timeout=300,stdin=subprocess.DEVNULL)
        print(r.stdout.strip());print("\n".join("SAYS "+x[:300] for x in r.stderr.strip().split("\n")[-6:] if x));good=r.returncode==0 and r.stdout.count("LOADS ")==len(mods)
        if not good:print("DOES NOT LOAD:","\n".join([x[:400] for x in r.stderr.splitlines() if "rror" in x and not x.lstrip()[:3].rstrip(" |").isdigit()][:5]) or r.stderr[-600:] or "exit %d without a word"%r.returncode)
        return 0 if good else 1
    finally:shutil.rmtree(d,ignore_errors=True)
def test():
    tree={"a/x.ts":b'import {n} from "./n.ts";import z from "zod"',"a/n.ts":b'export * from "../b/m.ts"',"b/m.ts":b"1","b/free.ts":b"2","a/t/\xf0\x9f\xa7\xaa.ts".encode() if 0 else "a/x.test.ts":b'import "./x.ts"'};held={"a/x.ts":{},"c.ts":{}}
    assert sorted(laid(tree,held,live=lambda p:None))==["a/n.ts","a/x.ts","b/m.ts"],"new files only when something laid loads them"
    two={k:v for k,v in tree.items() if k!="a/n.ts"};assert sorted(laid(two,held,live=lambda p:{"a/n.ts":tree["a/n.ts"]}.get(p)))==["a/n.ts","a/x.ts","b/m.ts"],"the first step stands on live already"
    assert imports("a/x.ts",'import "./n.ts";import("./gone.ts")',{"zod":"z","./old.ts":"a/old.ts"},{"a/n.ts"})=={"zod":"z","./n.ts":"a/n.ts"} and noted("a/t.json","{}",None,set())=={} and noted("a/x.ts",'import "./n.ts"',None,{"a/n.ts"})=={"./n.ts":"a/n.ts"};print("passes")
sys.exit(test() if sys.argv[1:]==["--test"] else main())
