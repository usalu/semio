"""🔎 Independent graph/compact identity and notice-ownership intersections."""
import copy,importlib.util,json
from pathlib import Path
D=Path(__file__).parent
def load(name):
 spec=importlib.util.spec_from_file_location(name,D/(name+".py"));mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod);return mod
raw=load("central-air-raw-admission");compact=load("compact-exact-oracle")
def rename(v,a,b):
 if isinstance(v,dict):return {(b if k==a else k):rename(x,a,b) for k,x in v.items()}
 if isinstance(v,list):return [rename(x,a,b) for x in v]
 return b if v==a else v
source=json.loads((D/"central-air-raw-graph.fixture.json").read_text())
for a,b in {"Central Run Switch":"Schedule 11","Central Supply Temperature":"Schedule 12","Central Always On":"Schedule 13"}.items():source=rename(source,a,b)
state={"air_loops":[],"air_system_designs":[],"setpoint_managers":[],"zones":[{"id":1,"multiplier":1}],"schedules":{11:1,12:32,13:1}}
fields=["Through: 12/31","For: AllDays","Until: 24:00","1"]
assert compact.oracle(fields)==[1.0]*24
notices=[{"code":"epjson.object.unknown-type","kind":"Fan:ConstantVolume","name":"Central Fan"},{"code":"epjson.schedule.unsupported-compact","kind":"Schedule:Compact","name":"Schedule 99"},{"code":"epjson.object.unknown-type","kind":"Other","name":"Keep"}]
doc=copy.deepcopy(source);del doc["Schedule:Constant"]["Schedule 11"];doc["Schedule:Compact"]={"Schedule 11":{"data":[{"field":v} for v in fields]}}
accepted,result,remaining,owners=raw.import_candidate(doc,state,notices)
assert not accepted and result==state and remaining==notices and not owners
conflict=copy.deepcopy(source);conflict["Schedule:Compact"]={"schedule 011":{"data":[{"field":v} for v in fields]}}
accepted,result,remaining,owners=raw.import_candidate(conflict,state,notices)
assert not accepted and result==state and remaining==notices and not owners
unrelated=copy.deepcopy(source);unrelated["Schedule:Compact"]={"Schedule 99":{"data":[{"field":"Through: 12/31"}]}}
assert compact.oracle(["Through: 12/31"]) is None
accepted,result,remaining,owners=raw.import_candidate(unrelated,state,notices)
assert accepted and len(owners)==17 and notices[1] in remaining and notices[2] in remaining and notices[0] not in remaining
print("PASS compact-vs-constant refusal, numeric identity collision and unrelated notice retention")
