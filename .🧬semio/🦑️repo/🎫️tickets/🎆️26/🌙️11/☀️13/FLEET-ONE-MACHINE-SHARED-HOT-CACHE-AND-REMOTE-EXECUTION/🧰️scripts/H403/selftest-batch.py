import importlib.util,json,os,subprocess,sys,tempfile
"""🧪 Self test of the batching scripts (typed decisions, crash-safe driver): pick-batch.py against a brute-force oracle written from the rule (dependencies landed, disjoint from running and from each other, solo alone) and batch-end.py against a hand-written batch JSON."""
here=os.path.dirname(os.path.abspath(__file__))
spec=importlib.util.spec_from_file_location("pb",os.path.join(here,"pick-batch.py"));pb=importlib.util.module_from_spec(spec);spec.loader.exec_module(pb)
d=tempfile.mkdtemp()
def stage(name,paths):
    for p in paths:
        f=os.path.join(d,name,"tree",p);os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"w").write("x")
    open(os.path.join(d,name,"stage.json"),"w").write(json.dumps({"bases":{}}))
    return os.path.join(d,name)
S={"A":stage("A",["a","x"]),"B":stage("B",["b"]),"C":stage("C",["x"]),"D":stage("D",["d"]),"E":stage("E",["e"]),"R":stage("R",["r"])}
log=os.path.join(d,"train.log")
open(log,"w").write("01:00:00 START U: repo land --rebase %s --lang=en\n01:10:00 END U rc=0 Landed\n01:11:00 START RUN: repo land --rebase %s --lang=en\n01:12:00 DONE Z rc=0 ok\n"%(S["R"],S["R"]))
q=os.path.join(d,"queue.txt")
lines=["A %s U"%S["A"],"B %s Z"%S["B"],"C %s"%S["C"],"D %s NOPE"%S["D"],"E %s"%S["E"],"R %s"%S["R"]]
open(q,"w").write("\n".join(lines)+"\n")
got=[i for i,_,_ in pb.pick(log,q,10)]
landed={"U","Z"};running_files={"r"}
exp=[];taken=set()
for line in lines:
    i,s,*a=line.split();f={"A":{"a","x"},"B":{"b"},"C":{"x"},"D":{"d"},"E":{"e"},"R":{"r"}}[i]
    if a and a[0] not in landed:continue
    if f&running_files or f&taken:continue
    exp.append(i);taken|=f
assert got==exp==["A","B","E"],(got,exp)
assert [i for i,_,_ in pb.pick(log,q,2)]==["A","B"]
assert [i for i,_,_ in pb.pick(log,q,10,{"B"})]==["B"]
solo=[i for i,_,_ in pb.pick(log,q,10,{"A"})];assert solo==["A"],solo
open(os.path.join(d,"b.json"),"w").write("noise\n"+json.dumps({"status":"landed","results":[{"id":"stage","status":"landed","rollback":"rb1"},{"id":"stage","status":"refused"},{"id":"stage","status":"refused"},{"id":"stage","status":"checked"}],"left":[{"id":"stage","reason":"red","detail":"gate x"},{"id":"stage","reason":"overlap"},{"id":"stage","reason":"bound-tests"}][:3]}))
sl=os.path.join(d,"solo.txt");open(sl,"w").write("");q2=os.path.join(d,"q2.txt");open(q2,"w").write("")
out=subprocess.run([sys.executable,"-I",os.path.join(here,"batch-end.py"),log,q2,sl,"B1","0",os.path.join(d,"b.json"),"A=%s:U"%S["A"],"B=%s:"%S["B"],"C=%s:"%S["C"],"D=%s:"%S["D"]],capture_output=True,text=True)
assert out.returncode==0,out.stderr
tail=open(log).read().splitlines()[-3:]
assert "DONE A rc=0" in open(log).read() and "DONE B rc=1" in open(log).read(),tail
assert open(q2).read().split()[:2]==["C",S["C"]] and "D" in open(q2).read(),open(q2).read()
assert open(sl).read().split()==["D"]

def run(left,rows,members,tag,env=None,prior="",status="refused"):
    l=os.path.join(d,tag+".log");open(l,"w").write(prior);qq=os.path.join(d,tag+".q");ss=os.path.join(d,tag+".s");open(qq,"w").write("");open(ss,"w").write("")
    j=os.path.join(d,tag+".json");open(j,"w").write(json.dumps({"status":status,"results":rows,"left":left}))
    o=subprocess.run([sys.executable,"-I",os.path.join(here,"batch-end.py"),l,qq,ss,"B2","2",j]+members,capture_output=True,text=True,env={**os.environ,**(env or {})});assert o.returncode==0,o.stderr
    return open(l).read(),open(qq).read(),open(ss).read()
M=["U=%s:K"%S["A"]]
failed={"id":"s","status":"failed","gates":[{"id":"tests","status":"failed","detail":["a.ts: NOT RUN (capacity): no capacity grant within 120 s","b.ts: red on the live tree too, not caused by this stage (1 failing test(s): x)"]}]}
log1,q1,_=run([{"id":"s","reason":"infrastructure","detail":"typecheck: host"}],[failed],M,"t1")
assert "REQUEUE U infra 1/6" in log1 and "DONE U" not in log1 and q1.split()==["U",S["A"],"K"],(log1,q1)
log2,q2_,_=run([{"id":"s","reason":"red","detail":"x"}],[{**failed,"refusal":"infrastructure","causes":["capacity"]}],M,"t2")
assert "REQUEUE U infra 1/6" in log2 and "capacity" in log2 and "DONE U" not in log2 and q2_.split()[0]=="U",(log2,q2_)
log3,q3,s3=run([{"id":"s","reason":"red","detail":"x","isolated":False}],[failed],M,"t3")
assert "REQUEUE U isolate 1/3" in log3 and "DONE U" not in log3 and q3.split()[0]=="U" and s3.split()==["U"],(log3,q3,s3)
log4,q4,s4=run([{"id":"s","reason":"red","detail":"x"}],[failed],M,"t4")
assert "DONE U rc=1" in log4 and q4=="" and s4=="" and "REQUEUE" not in log4,(log4,q4)
log5,q5,_=run([{"id":"s","reason":"red","detail":"a.ts: NOT RUN (capacity)"}],[{"id":"s","status":"failed","refusal":"caused","gates":[{"id":"tests","status":"failed","detail":["a.ts: NOT RUN (capacity): no capacity grant within 120 s"]}]}],M,"t5")
assert "DONE U rc=1" in log5 and q5=="" and "REQUEUE" not in log5,(log5,q5)
prior="".join("00:00:0%d REQUEUE U infra %d/6 x\n"%(n,n) for n in range(1,7))
log6,q6,_=run([{"id":"s","reason":"infrastructure","detail":"x"}],[failed],M,"t6",prior=prior)
assert "DONE U rc=1" in log6 and "infrastructure" in log6 and q6=="",(log6,q6)
prior="".join("00:00:0%d REQUEUE U isolate %d/3 x\n"%(n,n) for n in range(1,4))
log7,q7,_=run([{"id":"s","reason":"red","detail":"x","isolated":False}],[failed],M,"t7",prior=prior)
assert "DONE U rc=1" in log7 and q7=="",(log7,q7)
sd="Stale base: x/y/z/one.json changed in the live tree since it was staged\nStale base: x/two.ts changed in the live tree since it was staged"
log8,q8,_=run([{"id":"s","reason":"stale","detail":sd}],[{"id":"s","status":"refused"}],["R=%s:"%S["B"]],"t8")
assert "DONE R rc=1" in log8 and "restage needed" in log8 and q8=="",log8
qt=importlib.util.spec_from_file_location("qt",os.path.join(here,"qtool.py"));qtool=importlib.util.module_from_spec(qt);qt.loader.exec_module(qtool)
def env(tag,lines,log):
    base=os.path.join(d,tag);os.makedirs(base+"/in");open(base+"/queue.txt","w").write("".join(l+"\n" for l in lines));open(base+"/train.log","w").write(log);open(base+"/solo.txt","w").write("");return base
base=env("q1",["A /a","B /b","C /c"],"")
qtool.pop(base+"/queue.txt",base+"/in/B1.q",{"A","B"})
assert open(base+"/queue.txt").read()=="C /c\n" and open(base+"/in/B1.q").read()=="A /a\nB /b\n"
open(base+"/train.log","w").write("01:00:00 START B1: repo land batch --rebase /a /b --lang=en\n01:00:05 DONE A rc=0 Landed in batch B1\n")
assert qtool.restore(base+"/train.log",base+"/queue.txt",base+"/solo.txt",base+"/in","B1")==1
text=open(base+"/train.log").read()
assert open(base+"/queue.txt").read()=="B /b\nC /c\n" and "REQUEUE B cancel" in text and "REQUEUE A" not in text and "END B1 rc=130" in text and not os.path.exists(base+"/in/B1.q"),(open(base+"/queue.txt").read(),text)
assert qtool.restore(base+"/train.log",base+"/queue.txt",base+"/solo.txt",base+"/in","B1")==0
base=env("q2",["C /c"],"01:00:00 START B2: repo land batch --rebase /a /b --lang=en\n01:00:09 END B2 rc=0 batch of 2: done\n")
open(base+"/in/B2.q","w").write("A /a\n");assert qtool.restore(base+"/train.log",base+"/queue.txt",base+"/solo.txt",base+"/in","B2")==0 and open(base+"/queue.txt").read()=="C /c\n"
base=env("q3",["C /c"],"")
open(base+"/in/B3.q","w").write("A /a\n");open(base+"/in/B3.pid","w").write("999999\n")
assert qtool.sweep(base+"/train.log",base+"/queue.txt",base+"/solo.txt",base+"/in")==1 and open(base+"/queue.txt").read()=="A /a\nC /c\n" and "END" not in open(base+"/train.log").read()
open(base+"/in/B4.q","w").write("Z /z\n");open(base+"/in/B4.pid","w").write("%d\n"%os.getpid())
assert qtool.sweep(base+"/train.log",base+"/queue.txt",base+"/solo.txt",base+"/in")==0 and os.path.exists(base+"/in/B4.q")
import shutil,signal,time
sc=os.path.join(d,"scripts");os.makedirs(sc);fake=os.path.join(d,"bin");os.makedirs(fake)
for n in ("land-batch2.sh","qtool.py","batch-end.py"):shutil.copy(os.path.join(here,n),sc)
open(os.path.join(fake,"repo"),"w").write("#!/bin/sh\nif [ -n \"$FAKE_SLEEP\" ]; then exec sleep $FAKE_SLEEP; fi\nprintf '%s' \"$FAKE_JSON\"\n");os.chmod(os.path.join(fake,"repo"),0o755)
def drive(tag,fakejson=None,sleep=None,kill=False):
    base=env("d"+tag,["C /c"],"");b=base+"/in";ledger=b+"/B9.q";open(ledger,"w").write("A %s\nB %s\n"%(S["A"],S["B"]))
    e={**os.environ,"PATH":fake+":"+os.environ["PATH"]};
    if fakejson is not None:e["FAKE_JSON"]=json.dumps(fakejson)
    if sleep:e["FAKE_SLEEP"]=str(sleep)
    shutil.rmtree(sc+"/inflight",ignore_errors=True);os.symlink(b,sc+"/inflight")
    p=subprocess.Popen(["/bin/zsh",sc+"/land-batch2.sh",base,base+"/queue.txt",base+"/solo.txt","B9","A=%s:"%S["A"],"B=%s:"%S["B"]],env=e,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    if kill:
        for _ in range(100):
            if "START B9" in open(base+"/train.log").read():break
            time.sleep(0.1)
        time.sleep(0.5);p.send_signal(signal.SIGTERM)
    p.wait(timeout=60);os.unlink(sc+"/inflight")
    return base,p.returncode
base,rc=drive("kill",sleep=30,kill=True)
text=open(base+"/train.log").read()
assert rc==130 and "END B9 rc=130" in text and "REQUEUE A cancel" in text and "REQUEUE B cancel" in text and open(base+"/queue.txt").read().split()[:4]==["A",S["A"],"B",S["B"]] and not os.path.exists(base+"/in/B9.q"),(rc,text,open(base+"/queue.txt").read())
base,rc=drive("ok",fakejson={"status":"landed","results":[{"id":"x","status":"landed","rollback":"r1"},{"id":"y","status":"refused"}],"left":[{"id":"y","reason":"infrastructure","detail":"typecheck host"}],"runs":[]})
text=open(base+"/train.log").read()
assert rc==0 and "DONE A rc=0" in text and "REQUEUE B infra 1/6" in text and "END B9 rc=0" in text and "rc=130" not in text and open(base+"/queue.txt").read().split()[:2]==["C","/c"] and "B" in open(base+"/queue.txt").read().split(),(rc,text,open(base+"/queue.txt").read())
print("selftest ok")
