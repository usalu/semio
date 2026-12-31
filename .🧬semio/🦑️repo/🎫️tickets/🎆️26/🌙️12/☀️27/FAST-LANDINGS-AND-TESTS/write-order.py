#!/usr/bin/env python3
"""📮️ write-order.py <stage> <page> [--tests <file with one test per line>] [--papers <file, taken over as it stands>]: writes the landing order of a stage as a page: sum, files in their order (new ones first), the dry run against live at this moment, the exact command, the way back and the tests to run on live afterwards. It also lays the way back as `<name>-back-stage`: live's present text of every changed file, on the text of the stage; new files stay, nobody loads them then. It writes nothing on live. Exit 1 when the dry run does not pass or a receiving machine lacks what a changed file newly asks for (`receivers-have.py`); then no page is written."""
import hashlib,json,os,shutil,subprocess,sys,time
G=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");A=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py"
if len(sys.argv)<3:sys.exit(__doc__)
s,page=sys.argv[1:3];tests=[l.strip() for l in open(sys.argv[sys.argv.index("--tests")+1],encoding="utf8") if l.strip()] if "--tests" in sys.argv else []
papers=open(sys.argv[sys.argv.index("--papers")+1],encoding="utf8").read().strip().split("\n") if "--papers" in sys.argv else []
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();d=json.load(open(S+s+"/stage.json"));b=d["bases"];assert not d.get("deletes"),"deletes files: write that order by hand"
total=subprocess.run([sys.executable,"-I",G+"/stage-sum.py",s],capture_output=True,text=True).stdout.split()[0]
dry=subprocess.run([sys.executable,"-I",A,s],cwd=L,capture_output=True,text=True);last=dry.stdout.strip().split("\n")[-3:];at=time.strftime("%H:%M:%S")
if dry.returncode or not dry.stdout.strip().endswith("dry run, nothing written"):print(dry.stdout[-1500:],dry.stderr[-600:]);sys.exit(1)
has=subprocess.run([sys.executable,"-I",G+"/receivers-have.py",s],capture_output=True,text=True);asked=has.stdout.strip().split("\n")
if has.returncode:print("NO ORDER: a receiving machine would get a file that asks for something it does not have\n"+"\n".join(l for l in asked if not l.startswith("ok"))+has.stderr[-400:]);sys.exit(1)
tools=subprocess.run([sys.executable,"-I",G+"/starts-tools.py",s],capture_output=True,text=True)
if tools.returncode and "--tools-may-run" not in sys.argv:print("NO ORDER: the readiness stage tools would run again on the machines, or its plan changes (--tools-may-run once a-plain-store-is-no-leftover is live)\n"+tools.stdout+tools.stderr[-300:]);sys.exit(1)
BUN=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun");again=subprocess.run(["nice","-n","5",BUN,G+"/restarts-roles.ts",s],cwd=L,capture_output=True,text=True);roles=[l.strip() for l in again.stdout.split("\n") if l.startswith("   ")] if again.returncode==0 else ["not known: "+again.stderr[-200:]]
new=[p for p in b if b[p] is None];changed=[p for p in b if b[p]];back=s[:-6]+"-back-stage"
if changed and not os.path.exists(S+back):
    for p in changed:
        assert sha(L+p)==b[p],p;os.makedirs(os.path.dirname(S+back+"/tree/"+p),exist_ok=True);shutil.copyfile(L+p,S+back+"/tree/"+p)
    json.dump(dict(version=1,id=back,lane="agent",title="The way back of "+s,bases={p:sha(S+s+"/tree/"+p) for p in changed},deletes=[]),open(S+back+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
if changed:
    w=json.load(open(S+back+"/stage.json"))["bases"];assert w=={p:sha(S+s+"/tree/"+p) for p in changed} and all(sha(S+back+"/tree/"+p)==b[p] for p in changed),"the way back does not fit this text: "+back
out=[f"# 📮️ Landing order: `{s}`","",f"Sum `{total}`, {len(b)} files. {d.get('title','')}","","## Command, from the root of the checkout","","```bash",f'python3 -I "{A}" {s} --write',"```","",f"Dry run at {at}: "+"; ".join(last)+".","","## Receiving machines, g1-m03 among them","",*[f"- {l}" for l in asked if not l.startswith("ok")],f"- Readiness: {tools.stdout.strip()}",f"- Read at {time.strftime('%H:%M:%S')}, records first, then the machine itself.","","## Roles that restart on every machine (`restarts-roles.ts`)","",*[f"- {l}" for l in roles],"","## Files in their order","",*[f"{i}. {'new' if p in new else 'changed'} `{p}`" for i,p in enumerate(new+changed,1)],"","## Way back","",*(["```bash",f'python3 -I "{A}" {back} --write --receivers-read="roll-back of {s}"',"```","",f"It puts the {len(changed)} changed files back to live's text of {at}; new files stay and nobody loads them then. It fits only once the stage is live."] if changed else ["Not needed: only new files."]),"","## Papers","",*(papers or ["None named."]),"","## Tests to run on live afterwards","",*([f"- `{t}`" for t in tests] or ["None named."]),""]
open(page,"w",encoding="utf8").write("\n".join(out));print("written",page,total[:16],"| way back",back if changed else "-")
