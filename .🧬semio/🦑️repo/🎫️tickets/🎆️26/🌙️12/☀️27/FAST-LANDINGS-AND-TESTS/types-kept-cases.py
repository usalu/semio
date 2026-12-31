#!/usr/bin/env python3
"""🧪️ Does a kept build record give the diagnostics of a fresh call? Each case of types-kept-cases.json is an invented project: a first call, then for each step a change, a call with the KEPT record and a call with an EMPTY one. All rows must be equal, must be the expected (file, code) pairs, and the official compiler (TypeScript 5.9.3, the third party) must give the same pairs. usage: types-kept-cases.py [--official=no]"""
import json,os,re,subprocess,sys,tempfile
HERE=os.path.dirname(os.path.abspath(__file__));R=os.path.expanduser("~/Documents/semio")
NATIVE=[R+"/node_modules/@typescript/typescript-darwin-arm64/lib/tsc"];OFFICIAL=R+"/node_modules/typescript/lib/tsc.js"
BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
def write(path,text):
    os.makedirs(os.path.dirname(path),exist_ok=True);open(path,"w").write(text)
def config(box,roots,options):
    write(box+"/tsconfig.json",json.dumps({"compilerOptions":{"noEmit":True,"incremental":True,"tsBuildInfoFile":box+"/.record","strict":True,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","types":[],"pretty":False,**options},"include":[],"files":roots}))
def call(command,box,record):
    p=subprocess.run(command+["-p",box+"/tsconfig.json","--tsBuildInfoFile",record,"--listFiles"],cwd=box,capture_output=True,text=True)
    rows=[];loaded=[]
    for line in p.stdout.split("\n"):
        line=line.replace(box+"/","")
        if re.search(r"error TS\d+:",line) or (rows and line.startswith(" ")):rows.append(line)
    return rows
def pairs(rows):return sorted(f"{m[1]} {m[2]}" for m in (re.match(r"^(.+?)\(\d+,\d+\): error (TS\d+):",r) for r in rows) if m)
def run(case,official):
    with tempfile.TemporaryDirectory() as box:
        box=os.path.realpath(box)
        for path,text in case["files"].items():write(box+"/"+path,text)
        roots=case["roots"] or sorted(case["files"]);options=dict(case.get("options",{}))
        config(box,roots,options);call(NATIVE,box,box+"/.record");problems=[];differs=[]
        for number,step in enumerate(case["steps"],1):
            for path,text in step.get("set",{}).items():
                target=box+"/"+path
                if text is None:os.unlink(target);continue
                before=os.stat(target) if step.get("keep_time") else None;write(target,text)
                if before:os.utime(target,ns=(before.st_atime_ns,before.st_mtime_ns));assert os.stat(target).st_size==before.st_size
            roots=step.get("roots",[r for r in (case["roots"] or sorted({*roots,*(p for p,t in step.get("set",{}).items() if t is not None and "node_modules" not in p)})) if os.path.exists(box+"/"+r)]);options.update(step.get("options",{}));config(box,roots,options)
            if step.get("cut_record"):held=open(box+"/.record").read();write(box+"/.record",held[:len(held)//2])
            kept=call(NATIVE,box,box+"/.record");fresh=call(NATIVE,box,box+f"/.fresh{number}")
            if kept!=fresh:differs.append(f"step {number}: kept {kept} differs from fresh {fresh}")
            if pairs(fresh)!=sorted(step["expect"]):problems.append(f"step {number}: expected {step['expect']}, the compiler says {pairs(fresh)}")
            if official:
                other=pairs(call([BUN,OFFICIAL],box,box+f"/.official{number}"))
                if other!=pairs(fresh):problems.append(f"step {number}: TypeScript 5.9.3 says {other}, 7.0.2 {pairs(fresh)}")
        if bool(differs)!=case.get("kept_record_alone_differs",False):problems+=differs or ["the kept record now gives what a fresh call gives: the guard of types7-kept.ts may be looked at again"]
        return problems
if __name__=="__main__":
    official="--official=no" not in sys.argv;cases=json.load(open(HERE+"/types-kept-cases.json"))["cases"];failed=0
    for case in cases:
        problems=run(case,official);failed+=bool(problems);print(("FAIL " if problems else "ok   ")+case["name"]+" | "+case["why"],*problems,sep="\n     " if problems else "",flush=True)
    print(f"{len(cases)-failed} of {len(cases)} cases hold");sys.exit(bool(failed))
