"""🧪 Compare strict preflight gates with an independent SQLite decision."""
import importlib.util, json, os, sqlite3, sys
from pathlib import Path
sys.dont_write_bytecode=True
r=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("handoff_preflight",r/"hub-handoff-preflight.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
rows=json.loads((r/"hub-handoff-preflight-cases.json").read_text())
with sqlite3.connect(":memory:") as database:
    for row in rows["cases"]:
        oracle=database.execute("select min(value)=1 and count(*)=9 from json_each(?)",(json.dumps(row["gates"]),)).fetchone()[0]
        assert module.eligible(row["gates"])==bool(oracle)==row["eligible"],row
    assert not module.eligible({})
    assert module.seconds("0:13.58")==13.58
    assert module.seconds("1:02:03.5")==3723.5
    assert module.seconds("2-01:02:03")==176523
    assert module.no_observed_terminal(b"compiling another crate\n")
    assert not module.no_observed_terminal(b"Finished building os-hub\n")
    assert not module.no_observed_terminal(b'{"reason":"compiler-artifact","target":{"name":"os-hub"},"executable":"/tmp/os-hub"}\n')
    rows_by_pid={pid:{"birth":module.BIRTH,"parent":0,"group":pid,"state":"S","command":""} for pid in (module.RUNNER,module.SUPERVISOR,module.OWNER,module.LAUNCHER,module.OBSERVER)}
    rows_by_pid[module.SUPERVISOR].update(parent=module.RUNNER,command="hub-user-route-supervisor.py "+module.NAME)
    rows_by_pid[module.RUNNER]["command"]="hub-user-route-supervisor.py "+module.NAME
    rows_by_pid[module.OWNER].update(parent=module.SUPERVISOR,command="dev hub http://127.0.0.1:8789 --packages stdio,stdio-text,gis,sourcing,space")
    command="hub-continuation.py --run "+module.NAME+" owner.log owner.pid owner.exit "+module.BIRTH
    rows_by_pid[module.LAUNCHER].update(parent=module.SUPERVISOR,group=module.SUPERVISOR,command=command)
    rows_by_pid[module.OBSERVER].update(parent=module.LAUNCHER,command=command)
    assert module.processes_match(rows_by_pid)
    rows_by_pid[module.OBSERVER]["birth"]="different";assert not module.processes_match(rows_by_pid)
    rows_by_pid[module.OBSERVER]["birth"]=module.BIRTH;rows_by_pid[module.OBSERVER]["group"]=module.SUPERVISOR;assert not module.processes_match(rows_by_pid)
base=r/"🗑️generated"/("preflight-fixture-"+str(os.getpid()));base.mkdir()
log=base/"owner.log";log.write_text("compiling")
pid=base/"owner.pid";pid.write_text("12345")
exit_marker=base/"owner.exit"
spec=importlib.util.spec_from_file_location("preflight_observer",r/"hub-continuation.py")
observer=importlib.util.module_from_spec(spec);spec.loader.exec_module(observer);observer.GENERATED=base
args=["--run","fixture",str(log),str(pid),str(exit_marker),"Wed Dec 16 05:13:06 2026"]
assert observer.configuration(args)[-1]==12345
assert not observer.has_ready_marker(observer.read_log(log)[1])
try:observer.configuration(args[:2]+["/outside/log",*args[3:]])
except ValueError:pass
else:raise AssertionError("outside marker accepted")
print("preflight gates and owner parser passed")
