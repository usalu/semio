"""🧪 Self test of batch-end.py for typed infrastructure refusals: a stage whose result says `refusal: infrastructure` goes back to the queue as it is (same stage, same after), at most INFRA_RETRIES times, while a `refusal: caused` red does not."""
import json,os,subprocess,sys,tempfile
H=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","H403")
d=tempfile.mkdtemp();log=os.path.join(d,"train.log");q=os.path.join(d,"queue.txt");so=os.path.join(d,"solo.txt")
open(log,"w").write("");open(q,"w").write("");open(so,"w").write("")
def run(results,left,members,env={}):
    p=os.path.join(d,"b.json");open(p,"w").write(json.dumps({"status":"failed","results":results,"left":left}))
    r=subprocess.run([sys.executable,"-I",os.path.join(H,"batch-end.py"),log,q,so,"B1","1",p,*members],capture_output=True,text=True,env={**os.environ,**env});assert r.returncode==0,r.stderr
    return open(q).read()
infra={"id":"S1","status":"failed","gates":[{"id":"typecheck","status":"unverified","detail":["x"]}],"refusal":"infrastructure","causes":["host"]}
caused={"id":"S2","status":"failed","gates":[{"id":"tests","status":"failed","detail":["x [caused by this stage]"]}],"refusal":"caused"}
out=run([infra,caused],[{"id":"S1","reason":"red"},{"id":"S2","reason":"red"}],["S1=/p/s1:A,B","S2=/p/s2:"])
assert out.split("\n")[:-1]==["S1 /p/s1 A,B"],out
text=open(log).read();assert "REQUEUE S1 infra 1/6" in text and "DONE S2 rc=1" in text and "REQUEUE S2" not in text,text
open(q,"w").write("")
for k in range(2,4):
    out=run([infra],[{"id":"S1","reason":"red"}],["S1=/p/s1:A"],{"INFRA_RETRIES":"2"})
    print(k,repr(out))
assert "DONE S1 rc=1 Refused in batch B1 (infrastructure: host)" in open(log).read()
print("ok")
