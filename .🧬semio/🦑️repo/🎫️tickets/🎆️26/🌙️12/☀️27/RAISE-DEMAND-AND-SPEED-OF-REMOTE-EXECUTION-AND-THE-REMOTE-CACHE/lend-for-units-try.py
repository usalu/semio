"""🧪️ Tries lend-for-units.py with a made-up machine and a made-up drain command: disk, danger, sync process, foreign mark, failed renewal, signal, sudden death. Usage: python3 -I lend-for-units-try.py"""
import json,os,signal,subprocess,sys,tempfile,time
from concurrent.futures import ThreadPoolExecutor
H=os.path.dirname(os.path.abspath(__file__))
FAKE='''import json,sys,time,os
d=os.path.dirname(os.path.abspath(__file__));p=d+"/build-scheduler.drain.json";now=int(time.time()*1000);op,w=sys.argv[1:3];rows=json.load(open(p))["rows"]
open(d+"/calls","a").write(op+"\\n")
if os.path.exists(d+"/refuse") and op=="lend":sys.exit(1)
if op=="lend":rows=[r for r in rows if r["origin"]!="lend."+w]+[{"origin":"lend."+w,"reason":"x","setAtMs":now,"untilMs":now+4000}]
else:rows=[{"origin":w,"reason":next(a for a in sys.argv if a.startswith("--reason="))[9:],"setAtMs":now,"untilMs":now+10**8}]
json.dump({"rows":rows},open(p+".t","w"));os.replace(p+".t",p)'''
def case(name,change,wanted):
    with tempfile.TemporaryDirectory() as d:
        now=lambda:int(time.time()*1000);os.mkdir(d+"/m");put=lambda n,o:(json.dump(o,open(d+"/t","w")),os.replace(d+"/t",d+"/"+n))
        act={"startedMs":1,"turnMs":1000,"wallMs":now(),"total":1,"done":1};mem={"atMs":now(),"level":"calm","host":{"swapVolumeFreeMegabytes":40960,"availableMegabytes":8000,"swapUsedMegabytes":0}}
        put("m/activity.json",act);put("m/memory.json",mem);put("build-scheduler.drain.json",{"rows":[{"origin":"m","reason":"old","setAtMs":5,"untilMs":now()+10**8}]});put("build-scheduler.operations.json",{"operations":[]});open(d+"/drain.py","w").write(FAKE)
        p=subprocess.Popen([sys.executable,"-I",H+"/lend-for-units.py","m","1","26","240",d+"/log"],env={**os.environ,"LEND_TEST":d},stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        time.sleep(1.2);rows=json.load(open(d+"/build-scheduler.drain.json"))["rows"];opened=any(r["origin"]=="lend.m" for r in rows) and any(r["origin"]=="m" and r["reason"]=="old" for r in rows)
        change(p,put,act,mem,d)
        try:p.wait(20)
        except subprocess.TimeoutExpired:p.kill()
        time.sleep(4.2 if name=="sudden death" else 0);rows=json.load(open(d+"/build-scheduler.drain.json"))["rows"];live=[r for r in rows if r["untilMs"]>now()];mark=next((r["reason"] for r in live if r["origin"]=="m"),None);lent=any(r["origin"]=="lend.m" for r in live)
        good=opened and not lent and mark is not None and wanted in mark;print("ok  " if good else "FAIL",name,"| opened",opened,"| lent after",lent,"|",mark);return good
def disk(p,put,a,m,d):m["host"]["swapVolumeFreeMegabytes"]=20000;put("m/memory.json",m)
def danger(p,put,a,m,d):m["level"]="danger";put("m/memory.json",m)
def sync(p,put,a,m,d):a["startedMs"]=2;put("m/activity.json",a)
def foreign(p,put,a,m,d):put("build-scheduler.drain.json",{"rows":[{"origin":"m","reason":"by a person","setAtMs":9,"untilMs":int(time.time()*1000)+10**8}]})
def refuse(p,put,a,m,d):open(d+"/refuse","w").close()
def renews(p,put,a,m,d):
    time.sleep(7);assert open(d+"/calls").read().count("lend")>=3;p.send_signal(signal.SIGTERM)
CASES=[("disk",disk,"disk"),("danger",danger,"memory danger"),("new sync",sync,"sync started anew"),("foreign mark",foreign,"by a person"),("no renewal",refuse,"could not be renewed"),("renews, then a signal",renews,"watcher ended"),("sudden death",lambda p,*_:p.kill(),"old")]
with ThreadPoolExecutor(len(CASES)) as pool:results=list(pool.map(lambda c:case(*c),CASES))
sys.exit(0 if all(results) else 1)
