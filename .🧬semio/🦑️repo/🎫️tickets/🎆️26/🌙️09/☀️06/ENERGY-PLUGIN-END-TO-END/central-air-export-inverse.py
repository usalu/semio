"""🔎 Detached template-backed export transaction and inverse import comparison."""
import copy,importlib.util,json,math,sqlite3,subprocess,sys
from pathlib import Path
HERE=Path(__file__).parent;GEN=HERE/'🗑️generated'
def module(name,file):
 s=importlib.util.spec_from_file_location(name,HERE/file);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
oracle=module('inverse_oracle','central-air-export-inverse-oracle.py');raw=module('raw','central-air-raw-admission.py')
fixture=json.loads((HERE/'central-air-export-inverse.fixture.json').read_text());template=json.loads((HERE/'central-air-raw-graph.fixture.json').read_text())

def renamed(value,old,new):
 if isinstance(value,dict):return {(new if k==old else k):renamed(v,old,new) for k,v in value.items()}
 if isinstance(value,list):return [renamed(v,old,new) for v in value]
 if isinstance(value,str):return new if value==old else value
 return value

def graph(model):
 if not oracle.admit(model):raise ValueError('unsupported native model')
 if model['loop_name']!='Central Loop' or model['zone_name']!='ZONE ONE':raise ValueError('prototype name scope')
 unused=sorted(row['id'] for row in model['schedules'] if row['id'] not in (model['availability_id'],model['setpoint_id']) and row['value']==1)
 if not unused:raise ValueError('no always schedule')
 graph=copy.deepcopy(template)
 for old,new in {'Central Run Switch':f"Schedule {model['availability_id']}",'Central Supply Temperature':f"Schedule {model['setpoint_id']}",'Central Always On':f'Schedule {unused[0]}','ZoneHVAC:EquipmentConnections 1':'Central Zone Connections','Central Any Number':'semio Any Number'}.items():graph=renamed(graph,old,new)
 graph['AirLoopHVAC']['Central Loop']['design_supply_air_flow_rate']=model['flow_m3_s']
 fan=graph['Fan:ConstantVolume']['Central Fan'];fan.update(maximum_flow_rate=model['flow_m3_s'],pressure_rise=model['fan_pressure_pa'],fan_total_efficiency=model['fan_efficiency'])
 heater=graph['Coil:Heating:Electric']['Central Heater'];heater.update(nominal_capacity=model['heating_capacity_w'],efficiency=model['heating_efficiency'])
 graph['AirTerminal:SingleDuct:ConstantVolume:NoReheat']['Central Terminal']['maximum_air_flow_rate']=model['flow_m3_s']
 graph['ScheduleTypeLimits']['Central Supply Temperature Limits'].update(lower_limit_value=model['minimum_c'],upper_limit_value=model['maximum_c'])
 graph['Schedule:Constant'][f"Schedule {model['setpoint_id']}"]['hourly_value']=model['setpoint_c']
 return graph,unused[0]

def transaction(base,model):
 staged,always_id=graph(model)
 if any(value and kind.startswith(raw.GRAPH_PREFIXES) for kind,value in base.items()):raise ValueError('existing graph ownership')
 nodes={row['name'].casefold() for row in raw.TOPOLOGY['objects'] if row['space']=='node'}
 names={name.casefold() for kind in raw.reverse.KINDS for name in staged[kind]}
 reserved=nodes|names|{'central supply temperature limits'}
 def strings(value):
  if isinstance(value,str):yield value
  elif isinstance(value,list):
   for item in value:yield from strings(item)
  elif isinstance(value,dict):
   for item in value.values():yield from strings(item)
 for kind,group in base.items():
  if kind.startswith('Output:') or not isinstance(group,dict):continue
  for name,record in group.items():
   if name.casefold() in reserved or any(value.casefold() in reserved for value in strings(record)):raise ValueError('foreign name or node collision')
 if base.get('ScheduleTypeLimits',{}).get('semio Any Number')!={'numeric_type':'Continuous','unit_type':'Dimensionless'}:raise ValueError('schedule limits precondition')
 run=f"Schedule {model['availability_id']}";temp=f"Schedule {model['setpoint_id']}";always=f'Schedule {always_id}'
 for name,value in ((run,1),(temp,model['setpoint_c']),(always,1)):
  rows=base.get('Schedule:Constant',{});matches=[(k,v) for k,v in rows.items() if k.casefold()==name.casefold()]
  if len(matches)!=1 or matches[0][1].get('hourly_value')!=value or matches[0][1].get('schedule_type_limits_name')!='semio Any Number':raise ValueError('schedule precondition')
 if any(name.casefold()=='central supply temperature limits' for name in base.get('ScheduleTypeLimits',{})):raise ValueError('limits collision')
 result=copy.deepcopy(base)
 for kind in raw.reverse.KINDS:result[kind]=copy.deepcopy(staged[kind])
 result['ScheduleTypeLimits']['Central Supply Temperature Limits']=copy.deepcopy(staged['ScheduleTypeLimits']['Central Supply Temperature Limits'])
 result['Schedule:Constant'][temp]=copy.deepcopy(staged['Schedule:Constant'][temp])
 return result,always_id

def base_document():
 source=renamed(json.loads((GEN/'central-air-native-explicit-schedules/case.epJSON').read_text()),'Central Any Number','semio Any Number')
 source['ScheduleTypeLimits']['semio Any Number']={'numeric_type':'Continuous','unit_type':'Dimensionless'}
 for kind in raw.reverse.KINDS:source.pop(kind)
 source['ScheduleTypeLimits'].pop('Central Supply Temperature Limits')
 source['Schedule:Constant']['Schedule 12']['schedule_type_limits_name']='semio Any Number'
 return source

def main():
 base=base_document();saved=copy.deepcopy(base)
 for case in fixture['cases']:
  model={**fixture['model'],**case['change']}
  try: result,always_id=transaction(base,model)
  except ValueError:
   assert not case['accepted'],case['name'];assert base==saved;continue
  assert case['accepted'],case['name'];assert base==saved
  candidate,owners=raw.prepare(result)
  assert len(owners)==17 and always_id==13
  for field in ('loop_id','design_id','manager_id','zone_id','supply_node_id','return_node_id','availability_id','setpoint_id','flow_m3_s','fan_pressure_pa','fan_efficiency','heating_capacity_w','heating_efficiency','minimum_c','maximum_c','setpoint_c'):
   assert candidate[field]==model[field],(case['name'],field,candidate[field],model[field])
  assert set(r['id'] for r in model['schedules'])=={11,12,13}
  if case['name']=='canonical':canonical=result
  if case['name']=='changed fan pressure':variant=result
 for field in ('flow_m3_s','fan_pressure_pa','fan_efficiency','heating_capacity_w','heating_efficiency','minimum_c','maximum_c','setpoint_c'):
  for value in (float('nan'),float('inf'),float('-inf')):
   candidate={**fixture['model'],field:value};assert not oracle.admit(candidate),(field,value)
 for mutate in (lambda d:d.setdefault('Fan:ConstantVolume',{}).update({'Existing':{}}),lambda d:d['ScheduleTypeLimits'].update({'CENTRAL SUPPLY TEMPERATURE LIMITS':{}}),lambda d:d['Schedule:Constant']['Schedule 12'].update(hourly_value=31),lambda d:next(iter(d['OtherEquipment'].values())).update(node='Central Fan Outlet'),lambda d:d.setdefault('Coil:Cooling:Water',{}).update({'Existing':{}}),lambda d:d['ScheduleTypeLimits']['semio Any Number'].update(lower_limit_value=0)):
  d=copy.deepcopy(base);mutate(d);prior=copy.deepcopy(d)
  try:transaction(d,fixture['model'])
  except ValueError:pass
  else:raise AssertionError('unsafe overwrite')
  assert d==prior
 print(f'PASS {len(fixture["cases"])} inverse cases and six atomic collision and schedule-limit refusals plus 24 nonfinite values')
 if '--simulate' in sys.argv:
  out=(GEN/'central-air-export-inverse').resolve();out.mkdir(parents=True,exist_ok=True)
  runtime=(GEN/'energyplus-oracle/runtime/energyplus').resolve();physics=module('physics','central-air-ep252-oracle.py')
  for name,doc,expected in (('canonical',canonical,250.0),('fan800',variant,800*.5/.6)):
   folder=out/name;folder.mkdir(parents=True,exist_ok=True);source=folder/'case.epJSON';source.write_text(json.dumps(doc,indent=2))
   conv=folder/'converted';conv.mkdir(exist_ok=True)
   run=subprocess.run([str(runtime),'--convert-only','--output-directory',str(conv),str(source)],cwd=folder,capture_output=True,text=True)
   if run.returncode:raise RuntimeError('conversion failed '+run.stderr[-1000:])
   sim=folder/'simulation';sim.mkdir(exist_ok=True)
   run=subprocess.run([str(runtime),'--output-directory',str(sim),str(conv/'case.idf')],cwd=sim,capture_output=True,text=True)
   errors=(sim/'eplusout.err').read_text() if (sim/'eplusout.err').exists() else ''
   if run.returncode or '** Severe  **' in errors or '**  Fatal  **' in errors:raise RuntimeError(errors[-3000:])
   rows=physics.load_rows(sim/'eplusout.sql');powers=[physics.value(row,'Central Fan','Fan Electricity Rate') for row in rows.values()]
   assert len(powers)>0 and all(math.isclose(power,expected,rel_tol=0.01,abs_tol=1) for power in powers)
   print(f'PASS {name}: {len(powers)} detailed fan samples at {expected:.6f} W')
if __name__=='__main__':main()
