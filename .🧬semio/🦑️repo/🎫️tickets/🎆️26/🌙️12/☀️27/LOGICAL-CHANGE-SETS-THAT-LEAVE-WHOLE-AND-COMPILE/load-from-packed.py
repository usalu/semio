#!/usr/bin/env python3
"""📦️ load-from-packed.py [--together] [--stage=<name>[,<name>...]] [--snapshot=<file.json> --loader=<file.loader.js> --contents=<folder named contents>] <module path>...: do these modules load from a packed copy of the tool, as they do after a promotion?

Without --snapshot it takes the task kernel promoted on this machine. With --together they are imported at the same time, else one after the other. With --stage the files of the stages, a later one over an earlier one, take the place of the packed ones (only files the copy already holds; imports as before). A private copy of the loader imports the modules instead of starting the kernel, so no command runs and no pointer moves; everything written lies in a temporary folder that is removed. --land="change status --language=en" then also runs that `repo land` command from the packed copy (only for commands that read). Exit 0: all load. 1: one does not. 2: not tried."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
L="/Users/ueli/Documents/semio/";C=L+".🧬semio/🦑️repo/⚡️cache/implementation/";H=os.path.expanduser("~/.local/share/semio/")
BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
LAND="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts";START="await module.runCapturedBuildSourceV1(args,";sha=lambda b:hashlib.sha256(b).hexdigest()
def main():
    o=dict(a[2:].split("=",1) for a in sys.argv[1:] if a.startswith("--") and "=" in a);mods=[a for a in sys.argv[1:] if not a.startswith("--")]
    if not mods:print(__doc__);return 2
    if "snapshot" in o:snap,load,contents=o["snapshot"],o["loader"],o["contents"]
    else:
        K=C+"b5e4440be21acca0/";c=json.load(open(K+"current.json"));snap,load,contents=K+c["digest"]+".json",K+c["loader"]+".loader.js",C+"contents"
    d=tempfile.mkdtemp(prefix="packed-")
    try:
        raw=open(snap,"rb").read();m=json.loads(raw);held={r["path"]:r for r in m["files"]}
        if "stage" in o:
            subprocess.run(["cp","-Rc",contents,d+"/contents"],check=True);contents=d+"/contents";n=0
            for S,b,F in((H+z+"/tree/",b,F) for z in o["stage"].split(",") for b,_,F in os.walk(H+z+"/tree/")):
                for f in F:
                    p=os.path.relpath(b+"/"+f,S)
                    if p not in held:print("not in the packed copy, left out:",p);continue
                    t=open(b+"/"+f,"rb").read();h=sha(t);held[p].update(sha256=h,size=len(t));os.makedirs(contents+"/"+h[:2],exist_ok=True);q=contents+"/"+h[:2]+"/"+h
                    if not os.path.exists(q):open(q,"wb").write(t);os.chmod(q,0o444)
                    n+=1
            if n==0:print("the stage changes nothing in the packed copy");return 2
            raw=json.dumps(m,ensure_ascii=False,separators=(",",":")).encode()
        for x in mods:
            if x not in held:print("not in the packed copy:",x);return 2
        s=d+"/"+sha(raw)+".json";open(s,"wb").write(raw);os.chmod(s,0o444);t=open(load,encoding="utf8").read()
        if t.count(START)!=1:print("the loader has another shape than this tool knows");return 2
        words=o.get("land","").split();call="" if not words else "console.log('ENDED '+await (await import('semio-source:"+m["root"]+"/"+LAND+"')).runLandCliV1(value.root,"+json.dumps(words)+",process.env));"
        names=json.dumps([m["root"]+"/"+x for x in mods],ensure_ascii=False);say="console.log('LOADS '+one.slice(value.root.length+1));"
        t=t.replace(START,("await Promise.all("+names+".map(async one=>{await import('semio-source:'+one);"+say+"}));" if "--together" in sys.argv else "for(const one of "+names+"){await import('semio-source:'+one);"+say+"}")+call+"process.exit(0);"+START)
        l=d+"/"+sha(t.encode())+".loader.js";open(l,"w",encoding="utf8").write(t);os.chmod(l,0o444)
        env={k:os.environ[k] for k in("PATH","HOME","LANG","USER") if k in os.environ}|{"SEMIO_CAPTURED_SOURCE_FILE":s,"SEMIO_CONTENTS_DIRECTORY":os.path.dirname(os.path.abspath(contents)),"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0","TMPDIR":d}
        env|={k:v for k,v in os.environ.items() if k.startswith("SEMIO_FLEET")} if "land" in o else {}
        r=subprocess.run([BUN,l,sha(raw)],cwd=L,env=env,capture_output=True,text=True,timeout=300,stdin=subprocess.DEVNULL)
        print(r.stdout.strip());good=r.returncode==0 and r.stdout.count("LOADS ")==len(mods)
        if not good:print("DOES NOT LOAD:","\n".join([x[:400] for x in r.stderr.splitlines() if "rror" in x and not x.lstrip()[:3].rstrip(" |").isdigit()][:5]) or r.stderr[-600:] or "exit %d without a word"%r.returncode)
        return 0 if good else 1
    finally:shutil.rmtree(d,ignore_errors=True)
sys.exit(main())
