#!/usr/bin/env python3
"""🧪️ apply-stage-receivers-test.py [<apply-stage>]: the dry run of the candidate against the real machines of today. The gate step is refused while g1-m03 lacks `hold-and-wait`, an exception without a reason is refused, one with a reason passes, the upload fix passes. Never calls --write. Says SKIPPED for a case whose ground is gone (g1-m03 has the file, or the stage is live)."""
import os,shutil,subprocess,sys,tempfile
from concurrent.futures import ThreadPoolExecutor
G=os.path.dirname(os.path.abspath(__file__));P=sys.argv[1] if len(sys.argv)>1 else G+"/apply-stage.candidate.py";R=os.path.expanduser("~/Documents/semio");HOME=G+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/";box=tempfile.mkdtemp()
for f in os.listdir(HOME):
    if f.endswith(".py") and f!="apply-stage.py":os.symlink(os.path.abspath(HOME+f),box+"/"+f)
shutil.copyfile(P,box+"/apply-stage.py");P=box+"/apply-stage.py"
def dry(*a):r=subprocess.run([sys.executable,"-I",P,*a],cwd=R,capture_output=True,text=True);return r.returncode,r.stdout+r.stderr
gate="third-step-of-the-refusal-stage";cases=[(gate,),(gate,"--receivers-read="),(gate,"--receivers-read=trial of the test"),("an-upload-opens-its-file-when-it-is-read-stage",)]
with ThreadPoolExecutor(4) as pool:got=list(pool.map(lambda c:dry(*c),cases))
every="all 15 have it" in got[0][1];bad=0
for (name,*flag),(code,text),want in zip(cases,got,(1,1,0,0)):
    if name==gate and every and want:print("SKIPPED: every machine has it now |",name,*flag);continue
    ok=code==want and ("receiving machine lacks" in text)==(want==1) and ("dry run, nothing written" in text)==(want==0);bad+=not ok;print("ok" if ok else "WRONG",code,name,*flag,"" if ok else "\n"+text[-500:],sep=" | ")
sys.exit(1 if bad else 0)
