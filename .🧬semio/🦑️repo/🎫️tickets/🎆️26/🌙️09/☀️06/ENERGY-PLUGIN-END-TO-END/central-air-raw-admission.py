"""🔎 Detached strict raw epJSON graph admission and post-commit ownership prototype."""
import copy,importlib.util,json,math,re,sqlite3
from pathlib import Path
HERE=Path(__file__).parent;GEN=HERE/'🗑️generated'
spec=importlib.util.spec_from_file_location('reverse',HERE/'central-air-reverse-test.py');reverse=importlib.util.module_from_spec(spec);spec.loader.exec_module(reverse)
BASE=reverse.REFERENCE
CANDIDATE=json.loads((HERE/'central-air-native-admission.fixture.json').read_text())['candidate']
GRAPH_PREFIXES=('AirLoopHVAC','ZoneHVAC:','AirTerminal:','Fan:','Coil:','AvailabilityManager','SetpointManager:','Branch','Connector','NodeList','OutdoorAir:')
TOPOLOGY=json.loads((HERE/'central-air-topology.fixture.json').read_text())

def numeric_ids(doc):
 db=sqlite3.connect(':memory:');db.execute('create table ids(name text collate nocase unique,id integer unique)')
 try:
  for kind,rows in doc.items():
   if not kind.startswith('Schedule:') or not isinstance(rows,dict): continue
   for name in rows:
    m=re.fullmatch(r'(?i:schedule) ([0-9]+)',name)
    if name.lower().startswith('schedule ') and not m: raise ValueError('invalid numeric schedule name')
    n=int(m.group(1)) if m else None
    if n is not None and n>4294967295: raise ValueError('schedule numeric overflow')
    db.execute('insert into ids values (?,?)',(name,n))
  return dict(db.execute('select lower(name),id from ids'))
 except sqlite3.IntegrityError as e: raise ValueError('ambiguous schedule') from e
 finally:db.close()

def prepare(doc):
 if len(doc.get('Zone',{}))!=1: raise ValueError('zone cardinality')
 for kind,values in doc.items():
  if values and kind.startswith(GRAPH_PREFIXES) and kind not in reverse.KINDS: raise ValueError('unsupported graph kind')
 bindings=reverse.recognize(doc);names=bindings['graph'];physical=bindings['physical'];ids=numeric_ids(doc)
 for kind in reverse.KINDS:
  if len(doc.get(kind,{}))!=1: raise ValueError('ambiguous graph owner')
 owners={(kind,next(iter(doc[kind]))) for kind in reverse.KINDS}
 for kind,name in owners:
  if not name.isascii(): raise ValueError('non-ascii owner')
 zone_name=names['zone one'];zones=doc['Zone'];matching=[v for n,v in zones.items() if n.isascii() and n.casefold()==zone_name]
 if len(matching)!=1 or matching[0].get('multiplier',1)!=1: raise ValueError('zone ownership')
 limits=[v for n,v in doc.get('ScheduleTypeLimits',{}).items() if n.casefold()==names['central any number']]
 if len(limits)!=1: raise ValueError('availability schedule limits')
 limit=limits[0]
 if limit!={} and not (set(limit)=={'numeric_type','unit_type'} and str(limit['numeric_type']).lower()=='continuous' and str(limit['unit_type']).lower()=='dimensionless'): raise ValueError('availability schedule limits')
 node_names={names[row['name'].casefold()] for row in TOPOLOGY['objects'] if row['space']=='node'}
 if not all(name.isascii() for name in node_names): raise ValueError('non-ascii node')
 def strings(value):
  if isinstance(value,str): yield value
  elif isinstance(value,list):
   for item in value: yield from strings(item)
  elif isinstance(value,dict):
   for item in value.values(): yield from strings(item)
 for kind,rows in doc.items():
  if kind.startswith('Output:') or not isinstance(rows,dict): continue
  for name,record in rows.items():
   if (kind,name) in owners: continue
   if any(s.casefold() in node_names for s in strings(record)): raise ValueError('external node consumer')
 aid=ids.get(names['central run switch']);sid=ids.get(names['central supply temperature']);yid=ids.get(names['central always on'])
 if None in (aid,sid,yid) or len({aid,sid,yid})!=3: raise ValueError('noncanonical schedule identity')
 c={**CANDIDATE,'availability_id':aid,'setpoint_id':sid,'always_id':yid,'flow_m3_s':physical['flow'],
    'fan_pressure_pa':physical['fan_pressure'],'fan_efficiency':physical['fan_efficiency'],
    'heating_capacity_w':physical['capacity'],'heating_efficiency':physical['coil_efficiency'],
    'minimum_c':physical['minimum'],'maximum_c':physical['maximum'],'setpoint_c':physical['temperature']}
 oracle_spec=importlib.util.spec_from_file_location('native_oracle',HERE/'central-air-native-admission-oracle.py');oracle=importlib.util.module_from_spec(oracle_spec);oracle_spec.loader.exec_module(oracle)
 if not oracle.admit(c):raise ValueError('native references or values')
 return c,owners

def import_candidate(doc,state,notices,commit=True):
 try: candidate,owners=prepare(doc)
 except (ValueError,KeyError,TypeError): return False,copy.deepcopy(state),copy.deepcopy(notices),set()
 if not commit: return False,copy.deepcopy(state),copy.deepcopy(notices),set()
 result=copy.deepcopy(state)
 if any(result.get(key) for key in ('air_loops','air_system_designs','setpoint_managers','ideal_loads','zone_equipment','thermostats','humidistats','plant_loops','outdoor_air_systems','mechanical_ventilations')): return False,copy.deepcopy(state),copy.deepcopy(notices),set()
 if result.get('zones') != [{'id':1,'multiplier':1}] or result.get('schedules')!={candidate['availability_id']:1,candidate['setpoint_id']:candidate['setpoint_c'],candidate['always_id']:1}: return False,copy.deepcopy(state),copy.deepcopy(notices),set()
 result['air_loops']=[{'id':candidate['loop_id'],'zone_id':candidate['zone_id'],'flow_m3_s':candidate['flow_m3_s']}]
 result['setpoint_managers']=[{'id':candidate['manager_id'],'schedule_id':candidate['setpoint_id']}]
 result['air_system_designs']=[candidate]
 remaining=[]
 equipment=next(iter(doc['ZoneHVAC:EquipmentList'].values()))['equipment'][0]
 adu_ref=equipment['zone_equipment_name']
 adu_owned=any(kind=='ZoneHVAC:AirDistributionUnit' and name.casefold()==adu_ref.casefold() for kind,name in owners)
 for n in notices:
  owned=(n['kind'],n['name']) in owners
  if owned and n['code']=='epjson.object.unknown-type':continue
  if adu_owned and n['code']=='epjson.zone-equipment.unsupported-type' and n['kind']=='ZoneHVAC:AirDistributionUnit' and n['name']==adu_ref:continue
  remaining.append(copy.deepcopy(n))
 return True,result,remaining,owners
