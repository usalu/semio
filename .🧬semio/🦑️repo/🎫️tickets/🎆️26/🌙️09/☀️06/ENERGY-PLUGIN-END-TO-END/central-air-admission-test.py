"""🔎 Check detached CAV admission vectors and EnergyPlus 25.2 reference."""
import json
import math
from pathlib import Path

HERE=Path(__file__).resolve().parent
SCHEMA=json.loads((HERE/'central-air-admission.schema.json').read_text())
VECTORS=json.loads((HERE/'central-air-admission-vectors.json').read_text())
CASE=HERE/'🗑️generated/central-air-conversion/case.epJSON'

def admit(doc):
    props=SCHEMA['properties']
    if set(doc)!=set(SCHEMA['required']): return False
    for name,value in doc.items():
        rule=props[name]
        if 'const' in rule and (type(value)!=type(rule['const']) or value!=rule['const']): return False
        if 'enum' in rule and (type(value) not in (int,float) or value not in rule['enum']): return False
        kind=rule.get('type')
        if kind in ('integer','number'):
            if type(value) not in (int,float) or not math.isfinite(value): return False
            if kind=='integer' and (type(value)!=int): return False
            if 'minimum' in rule and value<rule['minimum']: return False
            if 'exclusiveMinimum' in rule and value<=rule['exclusiveMinimum']: return False
            if 'maximum' in rule and value>rule['maximum']: return False
    return (doc['loop_id']==doc['design_loop_id'] and doc['zone_id']==doc['terminal_zone_id']
        and doc['supply_node_id']!=doc['return_node_id'] and doc['flow']==doc['terminal_flow']
        and doc['minimum_temperature']<=doc['supply_temperature']<=doc['maximum_temperature'])

def main():
    for case in VECTORS['cases']:
        data=dict(VECTORS['base']); data.update(case.get('set',{}))
        if 'remove' in case: del data[case['remove']]
        assert admit(data)==case['accepted'],case
    for key in ('flow','terminal_flow','fan_pressure','fan_efficiency','heat_capacity','heat_efficiency','supply_temperature','minimum_temperature','maximum_temperature'):
        for value in (float('nan'),float('inf'),float('-inf')):
            assert not admit(dict(VECTORS['base'],**{key:value})),(key,value)
    d=json.loads(CASE.read_text())
    b=VECTORS['base']; loop=d['AirLoopHVAC']['Central Loop']; fan=d['Fan:ConstantVolume']['Central Fan']; coil=d['Coil:Heating:Electric']['Central Heater']; term=d['AirTerminal:SingleDuct:ConstantVolume:NoReheat']['Central Terminal']
    assert loop['design_supply_air_flow_rate']==fan['maximum_flow_rate']==term['maximum_air_flow_rate']==b['flow']==b['terminal_flow']
    assert (fan['pressure_rise'],fan['fan_total_efficiency'],coil['nominal_capacity'],coil['efficiency'])==(b['fan_pressure'],b['fan_efficiency'],b['heat_capacity'],b['heat_efficiency'])
    assert fan['air_inlet_node_name']==coil['air_outlet_node_name'] and fan['air_outlet_node_name']==loop['supply_side_outlet_node_names']
    limits=d['ScheduleTypeLimits']['Central Supply Temperature Limits']; schedule=d['Schedule:Constant']['Central Supply Temperature']; manager=d['SetpointManager:Scheduled']['Central Supply Setpoint']
    assert (limits['lower_limit_value'],limits['upper_limit_value'],limits['numeric_type'],limits['unit_type'])==(b['minimum_temperature'],b['maximum_temperature'],'Continuous','Temperature')
    assert schedule['hourly_value']==b['supply_temperature'] and schedule['schedule_type_limits_name']=='Central Supply Temperature Limits' and manager['schedule_name']=='Central Supply Temperature'
    assert d['Schedule:Constant']['Central Run Switch']['hourly_value']==b['availability']
    print(f'PASS {len(VECTORS["cases"])} vectors and 27 nonfinite negative cases; converted EnergyPlus reference matches admitted numeric projection and explicit control graph')

if __name__=='__main__': main()
