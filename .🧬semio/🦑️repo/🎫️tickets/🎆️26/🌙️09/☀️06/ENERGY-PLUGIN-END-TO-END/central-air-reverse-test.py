"""🔎 Detached narrow reverse recognition against the pinned converter graph."""
import copy,json,math
from pathlib import Path
P=Path(__file__).parent
REFERENCE=json.loads((P/'central-air-raw-graph.fixture.json').read_text())
KINDS=('AirLoopHVAC','BranchList','Branch','Fan:ConstantVolume','Coil:Heating:Electric','SetpointManager:Scheduled','SetpointManager:MixedAir','AirLoopHVAC:SupplyPath','AirLoopHVAC:ZoneSplitter','AirLoopHVAC:ReturnPath','AirLoopHVAC:ZoneMixer','AirTerminal:SingleDuct:ConstantVolume:NoReheat','ZoneHVAC:AirDistributionUnit','ZoneHVAC:EquipmentConnections','ZoneHVAC:EquipmentList','AvailabilityManager:Scheduled','AvailabilityManagerAssignmentList')
VARIABLE={('AirLoopHVAC','design_supply_air_flow_rate'):'flow',('Fan:ConstantVolume','maximum_flow_rate'):'fan_flow',('Fan:ConstantVolume','pressure_rise'):'fan_pressure',('Fan:ConstantVolume','fan_total_efficiency'):'fan_efficiency',('Coil:Heating:Electric','nominal_capacity'):'capacity',('Coil:Heating:Electric','efficiency'):'coil_efficiency',('AirTerminal:SingleDuct:ConstantVolume:NoReheat','maximum_air_flow_rate'):'terminal_flow'}
LITERALS={'Temperature','Coil:Heating:Electric','Fan:ConstantVolume','AirLoopHVAC:ZoneSplitter','AirLoopHVAC:ZoneMixer','AirTerminal:SingleDuct:ConstantVolume:NoReheat','ZoneHVAC:AirDistributionUnit','AvailabilityManager:Scheduled','SequentialLoad'}
def number(v):
 if type(v) not in (int,float) or not math.isfinite(v): raise ValueError('finite number required')
 return v
def recognize(doc):
 # Fail closed for entire competing equipment namespaces; this prototype does not inspect every EnergyPlus object kind.
 for kind,rows in doc.items():
  if kind not in KINDS and kind.startswith(('AirLoopHVAC','ZoneHVAC:','AirTerminal:','Fan:','Coil:','AvailabilityManager','SetpointManager:')) and rows: raise ValueError('unsupported graph kind')
 bindings={}; reverse={}; vals={}
 def bind(a,b):
  if not isinstance(b,str) or not b: raise ValueError('empty graph name')
  a=a.casefold();b=b.casefold()
  if a in bindings and bindings[a]!=b or b in reverse and reverse[b]!=a: raise ValueError('inconsistent graph identity')
  bindings[a]=b;reverse[b]=a
 def same(a,b,kind,key=''):
  if isinstance(a,dict):
   if not isinstance(b,dict) or set(a)!=set(b): raise ValueError('unsupported fields')
   for k,v in a.items(): same(v,b[k],kind,k)
  elif isinstance(a,list):
   if not isinstance(b,list) or len(a)!=len(b): raise ValueError('unsupported cardinality')
   for x,y in zip(a,b): same(x,y,kind,key)
  elif (kind,key) in VARIABLE: vals[VARIABLE[kind,key]]=number(b)
  elif isinstance(a,str):
   if a in LITERALS:
    if not isinstance(b,str) or a.casefold()!=b.casefold(): raise ValueError('unsupported component')
   else: bind(a,b)
  elif a!=b or type(a)!=type(b) and not (type(a) in (float,int) and type(b) in (float,int)): raise ValueError('unsupported value')
 for kind in KINDS:
  ref=REFERENCE[kind]; actual=doc.get(kind,{})
  if not isinstance(actual,dict) or len(actual)!=1: raise ValueError('ambiguous graph rows')
  (old,a),=ref.items(); (new,b),=actual.items(); bind(old,new); same(a,b,kind)
 def resolve(kind,old):
  wanted=bindings[old.casefold()]; rows=doc.get(kind,{}); matches=[v for n,v in rows.items() if n.casefold()==wanted]
  if len(matches)!=1: raise ValueError('ambiguous reference')
  return matches[0]
 zone=bindings['zone one']; matches=[n for n in doc.get('Zone',{}) if n.casefold()==zone]
 if len(matches)!=1: raise ValueError('ambiguous zone')
 for old in ('Central Run Switch','Central Always On'):
  s=resolve('Schedule:Constant',old)
  if set(s)!={'hourly_value','schedule_type_limits_name'} or number(s['hourly_value'])!=1: raise ValueError('unsupported availability')
  bind('Central Any Number',s['schedule_type_limits_name']); resolve('ScheduleTypeLimits','Central Any Number')
 schedule=resolve('Schedule:Constant','Central Supply Temperature')
 if set(schedule)!={'hourly_value','schedule_type_limits_name'}: raise ValueError('unsupported schedule')
 bind('Central Supply Temperature Limits',schedule['schedule_type_limits_name'])
 limits=resolve('ScheduleTypeLimits','Central Supply Temperature Limits')
 if set(limits)!={'lower_limit_value','upper_limit_value','numeric_type','unit_type'} or limits['numeric_type'].casefold()!='continuous' or limits['unit_type'].casefold()!='temperature': raise ValueError('unsupported bounds')
 vals.update(temperature=number(schedule['hourly_value']),minimum=number(limits['lower_limit_value']),maximum=number(limits['upper_limit_value']))
 if not (vals['flow']==vals['fan_flow']==vals['terminal_flow'] and vals['flow']>0 and vals['fan_pressure']>=0 and 0<vals['fan_efficiency']<=1 and vals['capacity']>0 and 0<vals['coil_efficiency']<=1 and vals['minimum']<=vals['temperature']<=vals['maximum']): raise ValueError('invalid physical values')
 return {'graph':bindings,'physical':vals}
def main():
 result=recognize(REFERENCE); assert result['physical']['flow']==.5 and result['physical']['minimum']==12 and result['physical']['maximum']==36
 def rename(value):
  if isinstance(value,dict): return {rename(k):rename(v) for k,v in value.items()}
  if isinstance(value,list): return [rename(v) for v in value]
  if isinstance(value,str) and value.lower().startswith('central '): return 'renamed '+value[8:]
  if isinstance(value,str) and value.casefold()=='zone one': return 'renamed zone'
  return value
 renamed=recognize(rename(REFERENCE)); assert renamed['physical']==result['physical'] and renamed['graph']!=result['graph']
 tests=[lambda d:d['Branch']['Central Main Branch']['components'].reverse(),lambda d:d['Fan:ConstantVolume']['Central Fan'].update(air_inlet_node_name='unknown'),lambda d:d['ScheduleTypeLimits']['Central Supply Temperature Limits'].update(numeric_type='Discrete'),lambda d:d['ScheduleTypeLimits']['Central Supply Temperature Limits'].update(upper_limit_value=float('inf')),lambda d:d['AirLoopHVAC'].update({'CENTRAL LOOP':{}}),lambda d:d.setdefault('Fan:VariableVolume',{}).update({'extra':{}}),lambda d:d['Fan:ConstantVolume']['Central Fan'].update(maximum_flow_rate=.3),lambda d:d['Branch']['Central Main Branch'].update(unknown=1)]
 for mutate in tests:
  d=copy.deepcopy(REFERENCE); mutate(d)
  try: recognize(d)
  except (ValueError,KeyError): pass
  else: raise AssertionError('unsafe admission')
 print(f'PASS genuine converted graph and {len(tests)} refusal cases')
if __name__=='__main__': main()
