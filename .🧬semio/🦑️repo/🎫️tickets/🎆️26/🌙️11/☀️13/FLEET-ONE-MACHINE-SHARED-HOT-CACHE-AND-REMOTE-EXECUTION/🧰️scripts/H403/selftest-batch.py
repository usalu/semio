import importlib.util,json,os,subprocess,sys,tempfile
"""🧪 Self test of the batching scripts: pick-batch.py against a brute-force oracle written from the rule (dependencies landed, disjoint from running and from each other, solo alone) and batch-end.py against a hand-written batch JSON."""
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
assert [i for i,_,_ in pb.pick(log,q,10,{"B"})]==["A","E"]
solo=[i for i,_,_ in pb.pick(log,q,10,{"A"})];assert solo==["A"],solo
open(os.path.join(d,"b.json"),"w").write("noise\n"+json.dumps({"status":"landed","results":[{"id":"stage","status":"landed","rollback":"rb1"},{"id":"stage","status":"refused"},{"id":"stage","status":"refused"},{"id":"stage","status":"checked"}],"left":[{"id":"stage","reason":"red","detail":"gate x"},{"id":"stage","reason":"overlap"},{"id":"stage","reason":"bound-tests"}][:3]}))
sl=os.path.join(d,"solo.txt");open(sl,"w").write("");q2=os.path.join(d,"q2.txt");open(q2,"w").write("")
out=subprocess.run([sys.executable,"-I",os.path.join(here,"batch-end.py"),log,q2,sl,"B1","0",os.path.join(d,"b.json"),"A=%s:U"%S["A"],"B=%s:"%S["B"],"C=%s:"%S["C"],"D=%s:"%S["D"]],capture_output=True,text=True)
assert out.returncode==0,out.stderr
tail=open(log).read().splitlines()[-3:]
assert "DONE A rc=0" in open(log).read() and "DONE B rc=1" in open(log).read(),tail
assert open(q2).read().split()[:2]==["C",S["C"]] and "D" in open(q2).read(),open(q2).read()
assert open(sl).read().split()==["D"]
def cap(path,rows):return {"id":"s","status":"failed","gates":[{"id":"typecheck","status":"passed","detail":[]},{"id":"tests","status":"failed","detail":rows}]}
CAPROW="a.ts: NOT RUN (capacity): no capacity grant within 120 s";LIVE="b.ts: red on the live tree too, not caused by this stage (1 failing test(s): x)";REAL="c.ts: failed without a named test: [green on the live tree: caused by this stage]"
def run(rows,tag,env=None,prior=""):
    l=os.path.join(d,tag+".log");open(l,"w").write(prior);qq=os.path.join(d,tag+".q");ss=os.path.join(d,tag+".s");open(qq,"w").write("");open(ss,"w").write("")
    j=os.path.join(d,tag+".json");open(j,"w").write(json.dumps({"status":"refused","results":rows[0],"left":rows[1]}))
    o=subprocess.run([sys.executable,"-I",os.path.join(here,"batch-end.py"),l,qq,ss,"B2","2",j]+rows[2],capture_output=True,text=True,env={**os.environ,**(env or {})});assert o.returncode==0,o.stderr
    return open(l).read(),open(qq).read(),os.path.join(d,"stale.txt")
red=[{"id":"s","reason":"red","detail":"x"}]
log1,q1,_=run(([cap("s",[CAPROW,LIVE])],red,["U=%s:K"%S["A"]]),"c1")
assert "REQUEUE U capacity 1/3" in log1 and "DONE U" not in log1 and q1.split()==["U",S["A"],"K"],(log1,q1)
log2,q2_,_=run(([cap("s",[CAPROW,REAL])],red,["U=%s:K"%S["A"]]),"c2")
assert "DONE U rc=1" in log2 and q2_=="" and "REQUEUE" not in log2,(log2,q2_)
log3,q3,_=run(([cap("s",[LIVE])],red,["U=%s:"%S["A"]]),"c3")
assert "DONE U rc=1" in log3 and q3=="" and "REQUEUE" not in log3,(log3,q3)
prior="".join("00:00:0%d REQUEUE U capacity %d/3 x\n"%(n,n) for n in (1,2,3))
log4,q4,_=run(([cap("s",[CAPROW])],red,["U=%s:"%S["A"]]),"c4",prior=prior)
assert "DONE U rc=1" in log4 and "(capacity)" in log4 and q4=="",(log4,q4)
log5,q5,_=run(([cap("s",[CAPROW])],red,["U=%s:"%S["A"]]),"c5",{"CAPACITY_RETRIES":"4"},prior)
assert "REQUEUE U capacity 4/4" in log5 and q5.split()[0]=="U",(log5,q5)
sd="Stale base: x/y/z/one.json changed in the live tree since it was staged\nStale base: x/two.ts changed in the live tree since it was staged"
log6,q6,sp=run(([{"id":"s","status":"refused"}],[{"id":"s","reason":"stale","detail":sd}],["R=%s:"%S["B"]]),"c6")
assert "DONE R rc=1" in log6 and "restage needed" in log6 and "z/one.json" in log6 and q6=="",log6
assert open(sp).read().split()[1:]==["R",S["B"],"x/y/z/one.json,x/two.ts"],open(sp).read()
print("selftest ok")
