import importlib.util,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
spec=importlib.util.spec_from_file_location("oracle",os.path.join(HERE,"..","🔼️upgrade","🐍️oracle","🐍️.py"));oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
fixture=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json")))
now=1_000_000_000
host={"version":1,"atMs":now,"platform":"darwin","cores":8,"totalMegabytes":16384,"availableMegabytes":12000,"pressure":"warn","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":0,"openFilesMaximum":1,"attachedImages":0}
def grant(id,operation,reserved,observed,**extra):
    return {"id":id,"operation":operation,"pid":10+len(id),"bootAtMs":0,"jobs":1,"cpu":1,"reservedMegabytes":reserved,"observedMegabytes":observed,"admittedAtMs":now-7_200_000,**extra}
waiter={"pid":30,"arrivedAtMs":now-3_600_000,"request":{"id":"idle-request","operation":"cargo","priority":"batch","minimumJobs":1,"preferredJobs":1,"fixedMegabytes":4000,"perJobMegabytes":0,"cpuPerJob":1}}
service=grant("service-one","interactive-service",1536,254);quiet=grant("quiet-one","run",512,100,quiet=True);compiling=grant("cargo-one","cargo",512,500)
cases=[
 ("a resident service alone does not count as work of ours",[service],"admit","override"),
 ("a resident service and a quiet run: the quiet run ends on its own and holds the override back",[service,quiet],"wait","pressure-warn"),
 ("a quiet run alone holds the override back",[quiet],"wait","pressure-warn"),
 ("a compiling grant holds the override back",[compiling],"wait","pressure-warn"),
 ("a compiling grant beside a service holds the override back",[service,compiling],"wait","pressure-warn"),
 ("an idle host admits it at once",[],"admit","override")]
rows=[]
for name,ledger,verdict,reason in cases:
    got=oracle.evaluate(fixture["policy"],host,ledger,[waiter],now)["decisions"][0]
    assert (got["verdict"],got["reason"])==(verdict,reason),(name,got)
    rows.append({"name":name,"policy":fixture["policy"],"now":now,"host":host,"ledger":ledger,"waiters":[waiter],"expected":{"verdict":verdict,"reason":reason}})
json.dump(rows,open(os.path.join(HERE,"🔣️.json"),"w"),ensure_ascii=False,indent=1);open(os.path.join(HERE,"🔣️.json"),"a").write("\n")
print("wrote",len(rows))
