"""🧪 Exercise actual converted foreign records, transaction and precise notice filtering."""
import copy,importlib.util,json,math,sqlite3,sys
from pathlib import Path
HERE=Path(__file__).parent
spec=importlib.util.spec_from_file_location('raw',HERE/'central-air-raw-admission.py');raw=importlib.util.module_from_spec(spec);spec.loader.exec_module(raw)
fixture=json.loads((HERE/'central-air-raw-admission.fixture.json').read_text())
source=json.loads((Path(sys.argv[1]) if len(sys.argv)>1 else HERE/'central-air-raw-graph.fixture.json').read_text())
def rename(v,old,new):
 if isinstance(v,dict):return {(new if k==old else k):rename(x,old,new) for k,x in v.items()}
 if isinstance(v,list):return [rename(x,old,new) for x in v]
 if isinstance(v,str):return new if v==old else v
 return v

def changed(which):
 d=copy.deepcopy(source)
 if which=='case_renamed':d=rename(d,'Central Fan','cENTRAL fAN')
 elif which=='adu_reference_case':d['ZoneHVAC:EquipmentList']['Central Zone Equipment']['equipment'][0]['zone_equipment_name']='cENTRAL aDU'
 elif which=='duplicate_node':d=rename(d,'Central Terminal Inlet','Central Zone Inlet')
 elif which=='dangling_terminal':d['ZoneHVAC:AirDistributionUnit']['Central ADU']['air_terminal_name']='Not present'
 elif which=='wrong_terminal_type':d['ZoneHVAC:AirDistributionUnit']['Central ADU']['air_terminal_object_type']='AirTerminal:SingleDuct:ConstantVolume:Reheat'
 elif which=='duplicate_loop_case':d['AirLoopHVAC']['CENTRAL LOOP']={}
 elif which=='unknown_field':d['Fan:ConstantVolume']['Central Fan']['unsupported_feature']=True
 elif which=='extra_cooling':d['Coil:Cooling:Water']={'Extra':{}}
 elif which=='numeric_schedule_alias':d['Schedule:Constant']['schedule 011']={'hourly_value':1}
 elif which=='external_node_reference':next(iter(d['OtherEquipment'].values()))['unknown_node_reference']='Central Terminal Inlet'
 elif which=='extra_fan':d['Fan:ConstantVolume']['Extra']={}
 elif which=='bad_fan_pressure':d['Fan:ConstantVolume']['Central Fan']['pressure_rise']=float('nan')
 elif which=='bad_schedule_limits':d['ScheduleTypeLimits']['Central Supply Temperature Limits']['upper_limit_value']=30
 elif which=='malformed_zone_multiplier':d['Zone']['ZONE ONE']['multiplier']='invalid'
 elif which=='extra_zone':d['Zone']['OTHER ZONE']={'multiplier':1}
 elif which=='dimensionless_limits':d['ScheduleTypeLimits']['Central Any Number'].update(numeric_type='Continuous',unit_type='Dimensionless')
 elif which=='unusable_limits':d['ScheduleTypeLimits']['Central Any Number']['lower_limit_value']=2
 elif which=='invalid_schedule_number':d['Schedule:File']={'Schedule 4294967296':{}}
 elif which=='foreign_schedule_alias':d['Schedule:File']={'schedule 011':{}}
 elif which in ('missing_native_schedule','conflicting_hvac'):pass
 elif which!='none':raise AssertionError(which)
 return d

def initial_notices(d):
 owned_kinds=[k for k in raw.reverse.KINDS if k not in ('ZoneHVAC:EquipmentList','ZoneHVAC:EquipmentConnections')]
 rows=[{'code':'epjson.object.unknown-type','kind':k,'name':n} for k in owned_kinds for n in d.get(k,{})]
 adu_ref=next(iter(d['ZoneHVAC:EquipmentList'].values()))['equipment'][0]['zone_equipment_name']
 rows.extend([{'code':'epjson.zone-equipment.unsupported-type','kind':'ZoneHVAC:AirDistributionUnit','name':adu_ref},
              {'code':'epjson.object.unknown-type','kind':'Fan:ConstantVolume','name':'Unrelated fan'},
              {'code':'epjson.unrelated','kind':'Fan:ConstantVolume','name':'Central Fan'},
              {'code':'epjson.zone-equipment.unsupported-type','kind':'Fan:ConstantVolume','name':'Central Fan'},
              {'code':'epjson.object.unknown-type','kind':'Other','name':'Keep me'}])
 return rows
for old,new in {'Central Run Switch':'Schedule 11','Central Supply Temperature':'Schedule 12','Central Always On':'Schedule 13'}.items():source=rename(source,old,new)

initial={'air_loops':[],'air_system_designs':[],'setpoint_managers':[],'zones':[{'id':1,'multiplier':1}],'schedules':{11:1,12:32,13:1},'unrelated':['keep']}
for case in fixture['cases']:
 d=changed(case['change']);notices=initial_notices(d);before=copy.deepcopy(d);context=copy.deepcopy(initial)
 if case['change']=='missing_native_schedule':context['schedules'].pop(11)
 if case['change']=='conflicting_hvac':context['thermostats']=[{'id':6000}]
 accepted,state,remaining,owners=raw.import_candidate(d,context,notices,case['commit'])
 assert accepted==case['accepted'],case['name']
 assert d==before or case['change']=='bad_fan_pressure'
 if accepted:
  assert len(owners)==17 and state['unrelated']==['keep'] and len(state['air_system_designs'])==1
  assert state['air_system_designs'][0]==raw.CANDIDATE
  adu_ref=next(iter(d['ZoneHVAC:EquipmentList'].values()))['equipment'][0]['zone_equipment_name']
  assert not any(n['code']=='epjson.zone-equipment.unsupported-type' and n['kind']=='ZoneHVAC:AirDistributionUnit' and n['name']==adu_ref for n in remaining)
  assert {'code':'epjson.object.unknown-type','kind':'Fan:ConstantVolume','name':'Unrelated fan'} in remaining
  assert {'code':'epjson.unrelated','kind':'Fan:ConstantVolume','name':'Central Fan'} in remaining
  assert {'code':'epjson.zone-equipment.unsupported-type','kind':'Fan:ConstantVolume','name':'Central Fan'} in remaining
  assert {'code':'epjson.object.unknown-type','kind':'Other','name':'Keep me'} in remaining
  assert not any(n['code']=='epjson.object.unknown-type' and (n['kind'],n['name']) in owners for n in remaining)
 else:assert state==context and remaining==notices and not owners,case['name']
print(f'PASS {len(fixture["cases"])} raw foreign graph, transaction and exact notice ownership cases')
