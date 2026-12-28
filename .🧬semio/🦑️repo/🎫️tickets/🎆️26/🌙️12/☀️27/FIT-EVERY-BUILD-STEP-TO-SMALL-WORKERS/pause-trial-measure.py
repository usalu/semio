"""⏱️ Times pause-trial.py on a made tree of 20,000 files (`python3 -I -B pause-trial-measure.py <scratch folder>`); removes the tree."""
import json, os, shutil, subprocess, sys, time
S=sys.argv[1]; B=S+"/measure"; SCRIPT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"pause-trial.py")
def put(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    with open(p,"w") as h: h.write(t)
ignore=open("/Users/ueli/Documents/semio/.gitignore").read()
for base in (B+"/root",B+"/hub"):
    put(base+"/.gitignore",ignore)
    for i in range(20000):
        put(f"{base}/\U0001f9f0\ufe0fframework/products/p{i//2000}/modules/m{i//200}/\U0001f9eatests{i//4}/file-{i}.ts","x\n")
    put(base+"/src/a.mjs","a old\n")
put(B+"/root/.cache/f/machine.json",'{"originId":"g1-m07"}'); put(B+"/hub/.cache/f/machine.json",'{"originId":"g1-server"}')
put(B+"/root/.cache/f/health.json",json.dumps({"wallMs":int(time.time()*1000),"findings":[]}))
put(B+"/entry/native/repo","b\n"); put(B+"/entry/state.json",'{"child":{"native":true}}'); os.makedirs(B+"/store")
put(B+"/stage/stage.json",'{"bases":{"src/a.mjs":null}}'); os.remove(B+"/root/src/a.mjs"); os.remove(B+"/hub/src/a.mjs"); put(B+"/stage/tree/src/a.mjs","a new\n")
put(B+"/backup.json",'{"version":1,"originId":"g1-m07","nothingUnsent":true}')
def run(name,*a,code=0):
    t=time.time(); d=subprocess.run(["/usr/bin/time","-l",sys.executable,"-I","-B",SCRIPT,*a],capture_output=True,text=True)
    rss=next((int(l.split()[0])//2**20 for l in d.stderr.split("\n") if "maximum resident" in l),None)
    cpu=next((l.split() for l in d.stderr.split("\n") if " real " in l),None)
    print(f"{name}: {time.time()-t:.1f} s wall, user {cpu and cpu[2]} sys {cpu and cpu[4]}, {rss} MiB, exit {d.returncode}",flush=True)
    if d.returncode!=code: print(d.stdout[-2000:],d.stderr[-3000:]); raise SystemExit(1)
    return d.stdout
c=["--root",B+"/root","--state",B+"/state","--entry",B+"/entry","--store",B+"/store"]
run("state","state",*c)
time.sleep(8)
put(B+"/root/.cache/f/sync.json",'{"version":1,"enabled":false}')
run("before","before",*c,"--stage",B+"/stage")
run("put","put",*c,"--backup",B+"/backup.json"); run("back","back",*c)
for i in range(0,20000,200):
    p=f"{B}/root/\U0001f9f0\ufe0fframework/products/p{i//2000}/modules/m{i//200}/\U0001f9eatests{i//4}/file-{i}.ts"; put(p,"y\n")
def three(label,*extra):
    run("wanted"+label,"wanted",*c,"--out",B+"/w.jsonl",*extra)
    run("list --paths"+label,"list","--root",B+"/hub","--paths",B+"/w.jsonl","--out",B+"/a.jsonl")
    print(run("compare"+label,"compare",*c,"--hub",B+"/a.jsonl",*extra,code=1).split("\n")[-3:])
three(""); three(" --everything","--everything")
shutil.rmtree(B)
