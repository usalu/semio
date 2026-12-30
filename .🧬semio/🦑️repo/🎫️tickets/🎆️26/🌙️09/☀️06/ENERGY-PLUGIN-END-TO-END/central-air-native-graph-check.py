"""🔎 Check deterministic named schedules on the verified foreign graph and run EnergyPlus."""
import copy,importlib.util,json,re,sqlite3,subprocess,sys
from pathlib import Path
HERE=Path(__file__).parent;GEN=HERE/'🗑️generated';FIX=json.loads((HERE/'central-air-native-admission.fixture.json').read_text())
NAMES={'Central Run Switch':'Schedule 11','Central Supply Temperature':'Schedule 12','Central Always On':'Schedule 13'}
def renamed(value):
 if isinstance(value,dict): return {NAMES.get(k,k):renamed(v) for k,v in value.items()}
 if isinstance(value,list): return [renamed(v) for v in value]
 if isinstance(value,str): return NAMES.get(value,value)
 return value
spec=importlib.util.spec_from_file_location('physical',HERE/'central-air-physical-roundtrip.py');physical=importlib.util.module_from_spec(spec);spec.loader.exec_module(physical)
physical.FIXTURE=renamed(physical.FIXTURE)
doc=renamed(json.loads((GEN/'central-air-conversion/case.epJSON').read_text()))
assert physical.compare(doc)
assert len(doc['Zone'])==1 and doc['Zone']['ZONE ONE']['multiplier']==1

def schedule_ids(document):
 db=sqlite3.connect(':memory:');db.execute('create table schedules(name text collate nocase unique,id integer unique)')
 for kind in ('Schedule:Constant','Schedule:Compact'):
  for name in document.get(kind,{}):
   m=re.fullmatch(r'(?i:schedule) (\d+)',name)
   if m:
    value=int(m.group(1));assert 0<=value<=4294967295
    db.execute('insert into schedules values (?,?)',(name,value))
 rows=dict(db.execute('select lower(name),id from schedules'));db.close();return rows
ids=schedule_ids(doc); assert {ids['schedule 11'],ids['schedule 12'],ids['schedule 13']}=={11,12,13}
c=FIX['candidate'];assert (c['availability_id'],c['setpoint_id'],c['always_id'])==(11,12,13)
assert doc['Schedule:Constant']['Schedule 11']['hourly_value']==1
assert doc['Schedule:Constant']['Schedule 12']['hourly_value']==c['setpoint_c']
assert doc['Schedule:Constant']['Schedule 13']['hourly_value']==1
reversed_doc=copy.deepcopy(doc);reversed_doc['Schedule:Constant']=dict(reversed(list(doc['Schedule:Constant'].items())))
assert schedule_ids(reversed_doc)==ids
bad=copy.deepcopy(doc);bad['Schedule:Constant']['schedule 011']={'hourly_value':1}
try:schedule_ids(bad)
except sqlite3.IntegrityError:pass
else:raise AssertionError('duplicate explicit numeric identity accepted')
for mutate in (lambda d:d['Branch']['Central Main Branch']['components'].reverse(),lambda d:d['SetpointManager:Scheduled']['Central Supply Setpoint'].update(schedule_name='Schedule 11'),lambda d:d.setdefault('Coil:Cooling:Water',{}).update({'extra':{}})):
 bad=copy.deepcopy(doc);mutate(bad)
 try: physical.compare(bad)
 except ValueError: pass
 else: raise AssertionError('invalid foreign graph accepted')
print('PASS verified graph, named schedule ID order, numeric collision and three foreign graph refusals')
if '--simulate' in sys.argv:
 out=(GEN/'central-air-native-explicit-schedules').resolve();out.mkdir(parents=True,exist_ok=True)
 source=out/'case.epJSON';source.write_text(json.dumps(doc,indent=2))
 runtime=(GEN/'energyplus-oracle/runtime/energyplus').resolve()
 run=subprocess.run([str(runtime),'--output-directory',str(out),str(source)],cwd=out,capture_output=True,text=True)
 errors=(out/'eplusout.err').read_text() if (out/'eplusout.err').exists() else ''
 if run.returncode or '** Severe  **' in errors or '**  Fatal  **' in errors: raise RuntimeError(errors[-3000:])
 spec=importlib.util.spec_from_file_location('physics',HERE/'central-air-ep252-oracle.py');physics=importlib.util.module_from_spec(spec);spec.loader.exec_module(physics)
 rows=physics.load_rows(out/'eplusout.sql');active,heated=physics.check_on(rows,True)
 reference=physics.load_rows(GEN/'central-air-physical-roundtrip/simulation-epjson/eplusout.sql')
 assert rows==reference
 print(f'PASS named-schedule EnergyPlus simulation: {active} active, {heated} unsaturated, all {len(rows)} detailed samples identical')
