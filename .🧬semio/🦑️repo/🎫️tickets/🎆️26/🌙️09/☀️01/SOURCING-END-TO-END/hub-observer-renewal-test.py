"""🧪 Check bounded observer renewal against independent SQLite decisions."""
import ast, importlib.util, json, os, sqlite3, sys, types
from pathlib import Path
sys.dont_write_bytecode = True
from hub_observer_policy import READINESS_TIMEOUT_STATUS, renewal_wait, supervise_continuations, owner_identity_valid, timeout_receipt_valid, authenticated_status

rows=json.loads(Path(__file__).with_name("hub-observer-renewal-cases.json").read_text())
assert rows["version"]==1
with sqlite3.connect(":memory:") as database:
    for row in rows["cases"]:
        oracle=database.execute("select case when ?=75 and ?=1 and ?=0 and ?>=1 then min(21600,?) else 0 end",(row["status"],row["owner"],row["attempt"],row["remaining"],row["remaining"])).fetchone()[0]
        actual=renewal_wait(row["status"],row["owner"],row["attempt"],row["remaining"])
        assert actual==oracle==row["expected"],row
calls=[]
now=[100.0]
def launch(index,wait):
    calls.append((index,wait))
    now[0]+=30
    return 75 if index==0 else 0
assert supervise_continuations(launch,lambda:True,lambda:now[0])==0
assert calls==[(0,21600),(1,21600)]
calls.clear()
assert supervise_continuations(launch,lambda:False,lambda:now[0])==75
assert calls==[(0,21600)]
assert supervise_continuations(lambda index,wait:0,lambda:(_ for _ in ()).throw(RuntimeError("must not check")),lambda:now[0])==0
calls.clear()
assert supervise_continuations(lambda index,wait:(calls.append((index,wait)) or 75),lambda:True,lambda:now[0])==75
assert len(calls)==2
assert supervise_continuations(lambda index,wait:75,lambda:(_ for _ in ()).throw(RuntimeError("identity unreadable")),lambda:now[0])==75
here=Path(__file__).resolve().parent
source=here/"hub-user-route-supervisor.py"
launch_definition=next(node for node in ast.walk(ast.parse(source.read_text())) if isinstance(node,ast.FunctionDef) and node.name=="launch")
spawn_calls=[]
def spawn(argv, **kwargs):
    spawn_calls.append((argv, kwargs))
    return types.SimpleNamespace(wait=lambda:0)
scope=dict(here=here,root=here,generated=here,name="owner",environment={},cut="c"*64,birth="owner-birth",
           log=here/"owner.log",pid_marker=here/"owner.pid",exit_marker=here/"owner.exit",
           owner=types.SimpleNamespace(pid=12345),owner_log_identity=(1,2),continuations=[],
           sys=sys,subprocess=types.SimpleNamespace(Popen=spawn),authenticated_status=authenticated_status,
           READINESS_TIMEOUT_STATUS=READINESS_TIMEOUT_STATUS)
exec(compile(ast.Module(body=[launch_definition],type_ignores=[]),str(source),"exec"),scope)
for index,attempt in [(0,"owner"),(1,"owner-r1")]:
    assert scope["launch"](index,123)==0
    argv,kwargs=spawn_calls[-1]
    assert argv[:4]==[sys.executable,str(here/"hub-continuation.py"),"--run",attempt]
    assert kwargs["env"]["S_HUB_EXPECTED_SOURCE_DIGEST"]=="c"*64
    assert kwargs["env"]["S_HUB_CONTINUATION_READY_SECONDS"]=="123"
spec=importlib.util.spec_from_file_location("synthetic_continuation",here/"hub-continuation.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
base=here/"🗑️generated"/("observer-timeout-fixture-"+str(os.getpid()));base.mkdir()
pid=base/"owner.pid";pid.write_text("12345")
log=base/"owner.log";log.write_text("owned")
identity=(log.stat().st_dev,log.stat().st_ino)
exit_marker=base/"owner.exit";lock=base/"lock"
validate=lambda alive=True,birth="birth":owner_identity_valid(12345,"birth",identity,lambda:alive,pid,exit_marker,log,lock,lambda _:birth)
assert validate()
assert not validate(alive=False) and not validate(birth="other")
pid.write_text("222");assert not validate();pid.write_text("12345")
exit_marker.write_text("1");assert not validate();exit_marker.unlink()
lock.mkdir();assert not validate();lock.rmdir()
log.rename(base/"old.log");log.write_text("replaced");assert not validate()
module.GENERATED=base
module.configuration=lambda args:("attempt",log,pid,base/"exit","birth",12345)
module.read_log=lambda *args:((1,2),b"")
module.ps=lambda *args:"birth"
ticks=iter((0.0,2.0))
module.time=types.SimpleNamespace(monotonic=lambda:next(ticks),sleep=lambda seconds:None)
previous=os.environ.get("S_HUB_CONTINUATION_READY_SECONDS")
os.environ["S_HUB_CONTINUATION_READY_SECONDS"]="1"
try:
    try:module.main()
    except module.ReadinessTimeout:pass
    else:raise AssertionError("readiness timeout not typed")
finally:
    if previous is None:os.environ.pop("S_HUB_CONTINUATION_READY_SECONDS",None)
    else:os.environ["S_HUB_CONTINUATION_READY_SECONDS"]=previous
for failure,expected_stage,expected_status in [(module.ReadinessTimeout("readiness"),"readiness-timeout",75),(TimeoutError("other"),"refused",1),(RuntimeError("identity"),"refused",1)]:
    seen=[]
    module.main=lambda:(_ for _ in ()).throw(failure)
    module.output=lambda stage,ok:seen.append((stage,ok))
    try:module.run_continuation()
    except SystemExit as error:assert error.code==expected_status
    else:raise AssertionError("expected exit")
    assert seen==[(expected_stage,False)] and not (base/"hub-continuation-lock").exists()
    if expected_status==75:
        receipt=json.loads((base/"attempt"/"readiness-timeout.json").read_text())
        facts=log.stat()
        assert timeout_receipt_valid(receipt,12345,"birth",(facts.st_dev,facts.st_ino))
        assert not timeout_receipt_valid(receipt,12346,"birth",(facts.st_dev,facts.st_ino))
        assert authenticated_status(75,receipt,12345,"birth",(facts.st_dev,facts.st_ino))==75
        assert authenticated_status(75,None,12345,"birth",(facts.st_dev,facts.st_ino))==1
        assert authenticated_status(0,None,12345,"birth",(facts.st_dev,facts.st_ino))==0
foreign=base/"hub-continuation-lock";foreign.mkdir()
try:
    try:module.run_continuation()
    except SystemExit as error:assert error.code==1
    else:raise AssertionError("foreign lock accepted")
    assert foreign.exists()
finally:
    foreign.rmdir()
print("observer renewal and readiness cases passed")
