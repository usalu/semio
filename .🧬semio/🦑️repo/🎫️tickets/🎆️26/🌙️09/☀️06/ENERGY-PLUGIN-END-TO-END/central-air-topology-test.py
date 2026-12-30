"""🔎 Check a detached, generation-independent topology contract using jsonschema and SQLite."""
import copy
import json
import sqlite3
import sys
from pathlib import Path
import re

ROOT = Path(__file__).parent
SCHEMA = json.loads((ROOT / 'central-air-topology.schema.json').read_text())
FIXTURE = json.loads((ROOT / 'central-air-topology.fixture.json').read_text())
SPACES = {
    'loop':'component','coil':'component','fan':'component','splitter':'component',
    'terminal':'component','distribution':'component','mixer':'component','zone':'zone',
    'run':'schedule','always':'schedule','temperature':'schedule','any_limits':'limits','temp_limits':'limits',
    **{k:'component' for k in ('branch_list','branch','supply_path','return_path','equipment_list','availability','availability_list','setpoint','mixed_setpoint')},
    **{k:'node' for k in (
        'supply_in','coil_out','supply_out','demand_in','terminal_in','zone_in',
        'zone_air','zone_return','demand_out')}
}
EXPECTED = {
    ('loop','branches'):'branch_list',('loop','availability'):'availability_list',
    ('branch_list','branch'):'branch',('branch','component_0'):'coil',('branch','in_0'):'supply_in',('branch','out_0'):'coil_out',
    ('branch','component_1'):'fan',('branch','in_1'):'coil_out',('branch','out_1'):'supply_out',
    ('supply_path','in'):'demand_in',('supply_path','component'):'splitter',('return_path','out'):'demand_out',('return_path','component'):'mixer',
    ('equipment_list','equipment'):'distribution',('zone','equipment'):'equipment_list',('availability_list','manager'):'availability',('availability','schedule'):'run',
    ('setpoint','schedule'):'temperature',('setpoint','node'):'supply_out',('mixed_setpoint','reference'):'supply_out',('mixed_setpoint','fan_in'):'coil_out',
    ('mixed_setpoint','fan_out'):'supply_out',('mixed_setpoint','node'):'coil_out',('temperature','limits'):'temp_limits',('run','limits'):'any_limits',('always','limits'):'any_limits',
    ('loop','supply_in'):'supply_in',('loop','supply_out'):'supply_out',
    ('loop','demand_in'):'demand_in',('loop','demand_out'):'demand_out',
    ('coil','in'):'supply_in',('coil','out'):'coil_out',('coil','availability'):'always',
    ('fan','in'):'coil_out',('fan','out'):'supply_out',('fan','availability'):'run',
    ('splitter','in'):'demand_in',('splitter','out'):'terminal_in',
    ('terminal','in'):'terminal_in',('terminal','out'):'zone_in',('terminal','availability'):'always',
    ('distribution','terminal'):'terminal',('distribution','out'):'zone_in',
    ('zone','in'):'zone_in',('zone','air'):'zone_air',('zone','return'):'zone_return',
    ('mixer','in'):'zone_return',('mixer','out'):'demand_out'
}

def check(doc):
    if set(doc) != {'objects','references'} or not isinstance(doc['objects'],list) or not isinstance(doc['references'],list):
        raise ValueError('invalid document')
    for row in doc['objects']:
        if set(row) != {'role','space','name'} or not isinstance(row['name'],str) or not re.fullmatch(r'(?=.*[^ ])[ -~]+',row['name']):
            raise ValueError('invalid object')
    for row in doc['references']:
        if set(row) != {'owner','field','target'} or not isinstance(row['target'],str) or not re.fullmatch(r'(?=.*[^ ])[ -~]+',row['target']):
            raise ValueError('invalid reference')
    db = sqlite3.connect(':memory:')
    db.executescript('''CREATE TABLE objects(role TEXT PRIMARY KEY, space TEXT NOT NULL, name TEXT NOT NULL COLLATE NOCASE, UNIQUE(space,name));
    CREATE TABLE refs(owner TEXT NOT NULL, field TEXT NOT NULL, target TEXT NOT NULL COLLATE NOCASE, PRIMARY KEY(owner,field));''')
    try:
        db.executemany('INSERT INTO objects VALUES (:role,:space,:name)', doc['objects'])
        db.executemany('INSERT INTO refs VALUES (:owner,:field,:target)', doc['references'])
    except sqlite3.IntegrityError as exc:
        raise ValueError('duplicate role, namespace name, or reference') from exc
    objects = dict(db.execute('SELECT role,space FROM objects'))
    if objects != SPACES:
        raise ValueError('unknown, missing, or incorrectly scoped object role')
    keys = set(db.execute('SELECT owner,field FROM refs'))
    if keys != set(EXPECTED):
        raise ValueError('unknown, missing, or ambiguous references')
    for (owner, field), role in EXPECTED.items():
        found = db.execute('''SELECT count(*) FROM refs r JOIN objects o ON o.name=r.target COLLATE NOCASE
                              WHERE r.owner=? AND r.field=? AND o.role=? AND o.space=?''',
                           (owner,field,role,SPACES[role])).fetchone()[0]
        if found != 1:
            raise ValueError('dangling or incorrect reference')
    return True

def main():
    assert check(FIXTURE)
    renamed = copy.deepcopy(FIXTURE)
    names = {row['name']:f"Renamed {i}" for i,row in enumerate(renamed['objects'])}
    for row in renamed['objects']:
        row['name'] = names[row['name']]
    for row in renamed['references']:
        row['target'] = names[row['target']].swapcase()
    assert check(renamed)
    def mutate(name):
        d=copy.deepcopy(FIXTURE)
        if name=='name_collision': d['objects'][2]['name']=d['objects'][1]['name'].swapcase()
        if name=='node_collision': d['objects'][11]['name']=d['objects'][10]['name'].swapcase()
        if name=='role_duplicate': d['objects'].append(copy.deepcopy(d['objects'][0]))
        if name=='wrong_space': d['objects'][1]['space']='schedule'
        if name=='missing_role': d['objects'].pop()
        if name=='reference_duplicate': d['references'].append(copy.deepcopy(d['references'][0]))
        if name=='missing_reference': d['references'].pop()
        if name=='dangling': d['references'][0]['target']='Missing node'
        if name=='miswired': d['references'][0]['target']='Central Fan Outlet'
        if name=='unsupported_field': d['references'][0]['extra']='unowned'
        if name=='non_ascii': d['objects'][0]['name']='Zürich'
        return d
    names=('name_collision','node_collision','role_duplicate','wrong_space','missing_role',
           'reference_duplicate','missing_reference','dangling','miswired','unsupported_field','non_ascii')
    for name in names:
        try: check(mutate(name))
        except ValueError: pass
        else: raise AssertionError(f'not refused: {name}')
    if len(sys.argv)>1:
        ep=json.loads(Path(sys.argv[1]).read_text())
        def one(kind):
            rows=ep[kind]
            if len(rows)!=1: raise ValueError(f'not one {kind}')
            return next(iter(rows.values()))
        loop=one('AirLoopHVAC'); coil=one('Coil:Heating:Electric'); fan=one('Fan:ConstantVolume')
        splitter=one('AirLoopHVAC:ZoneSplitter'); terminal=one('AirTerminal:SingleDuct:ConstantVolume:NoReheat')
        distribution=one('ZoneHVAC:AirDistributionUnit'); zone=one('ZoneHVAC:EquipmentConnections'); mixer=one('AirLoopHVAC:ZoneMixer')
        kinds={'loop':'AirLoopHVAC','coil':'Coil:Heating:Electric','fan':'Fan:ConstantVolume',
               'splitter':'AirLoopHVAC:ZoneSplitter','terminal':'AirTerminal:SingleDuct:ConstantVolume:NoReheat',
               'distribution':'ZoneHVAC:AirDistributionUnit','mixer':'AirLoopHVAC:ZoneMixer',
               'branch_list':'BranchList','branch':'Branch','supply_path':'AirLoopHVAC:SupplyPath',
               'return_path':'AirLoopHVAC:ReturnPath','equipment_list':'ZoneHVAC:EquipmentList',
               'availability':'AvailabilityManager:Scheduled','availability_list':'AvailabilityManagerAssignmentList',
               'setpoint':'SetpointManager:Scheduled','mixed_setpoint':'SetpointManager:MixedAir'}
        named={r['role']:r['name'] for r in FIXTURE['objects']}
        for role,kind in kinds.items():
            assert list(ep[kind])==[named[role]]
        assert zone['zone_name']==named['zone'] and named['zone'] in ep['Zone']
        for role in ('run','always','temperature'): assert named[role] in ep['Schedule:Constant']
        for role in ('any_limits','temp_limits'): assert named[role] in ep['ScheduleTypeLimits']
        branch_list=one('BranchList'); branch=one('Branch'); supply_path=one('AirLoopHVAC:SupplyPath'); return_path=one('AirLoopHVAC:ReturnPath')
        equipment=one('ZoneHVAC:EquipmentList'); av=one('AvailabilityManager:Scheduled'); av_list=one('AvailabilityManagerAssignmentList')
        setpoint=one('SetpointManager:Scheduled'); mixed=one('SetpointManager:MixedAir'); schedules=ep['Schedule:Constant']
        assert len(branch_list['branches'])==len(supply_path['components'])==len(return_path['components'])==len(equipment['equipment'])==len(av_list['managers'])==1
        assert len(branch['components'])==2
        assert [x['component_object_type'] for x in branch['components']]==['Coil:Heating:Electric','Fan:ConstantVolume']
        assert supply_path['components'][0]['component_object_type']=='AirLoopHVAC:ZoneSplitter'
        assert return_path['components'][0]['component_object_type']=='AirLoopHVAC:ZoneMixer'
        assert equipment['equipment'][0]['zone_equipment_object_type']=='ZoneHVAC:AirDistributionUnit'
        assert av_list['managers'][0]['availability_manager_object_type']=='AvailabilityManager:Scheduled'
        projected={
          ('loop','branches'):loop['branch_list_name'],('loop','availability'):loop['availability_manager_list_name'],('branch_list','branch'):branch_list['branches'][0]['branch_name'],
          ('branch','component_0'):branch['components'][0]['component_name'],('branch','in_0'):branch['components'][0]['component_inlet_node_name'],('branch','out_0'):branch['components'][0]['component_outlet_node_name'],
          ('branch','component_1'):branch['components'][1]['component_name'],('branch','in_1'):branch['components'][1]['component_inlet_node_name'],('branch','out_1'):branch['components'][1]['component_outlet_node_name'],
          ('supply_path','in'):supply_path['supply_air_path_inlet_node_name'],('supply_path','component'):supply_path['components'][0]['component_name'],
          ('return_path','out'):return_path['return_air_path_outlet_node_name'],('return_path','component'):return_path['components'][0]['component_name'],
          ('equipment_list','equipment'):equipment['equipment'][0]['zone_equipment_name'],('zone','equipment'):zone['zone_conditioning_equipment_list_name'],
          ('availability_list','manager'):av_list['managers'][0]['availability_manager_name'],('availability','schedule'):av['schedule_name'],
          ('setpoint','schedule'):setpoint['schedule_name'],('setpoint','node'):setpoint['setpoint_node_or_nodelist_name'],
          ('mixed_setpoint','reference'):mixed['reference_setpoint_node_name'],('mixed_setpoint','fan_in'):mixed['fan_inlet_node_name'],('mixed_setpoint','fan_out'):mixed['fan_outlet_node_name'],('mixed_setpoint','node'):mixed['setpoint_node_or_nodelist_name'],
          ('temperature','limits'):schedules['Central Supply Temperature']['schedule_type_limits_name'],('run','limits'):schedules['Central Run Switch']['schedule_type_limits_name'],('always','limits'):schedules['Central Always On']['schedule_type_limits_name'],
          ('loop','supply_in'):loop['supply_side_inlet_node_name'],('loop','supply_out'):loop['supply_side_outlet_node_names'],
          ('loop','demand_in'):loop['demand_side_inlet_node_names'],('loop','demand_out'):loop['demand_side_outlet_node_name'],
          ('coil','in'):coil['air_inlet_node_name'],('coil','out'):coil['air_outlet_node_name'],('coil','availability'):coil['availability_schedule_name'],
          ('fan','in'):fan['air_inlet_node_name'],('fan','out'):fan['air_outlet_node_name'],('fan','availability'):fan['availability_schedule_name'],
          ('splitter','in'):splitter['inlet_node_name'],('splitter','out'):splitter['nodes'][0]['outlet_node_name'],
          ('terminal','in'):terminal['air_inlet_node_name'],('terminal','out'):terminal['air_outlet_node_name'],('terminal','availability'):terminal['availability_schedule_name'],
          ('distribution','terminal'):distribution['air_terminal_name'],('distribution','out'):distribution['air_distribution_unit_outlet_node_name'],
          ('zone','in'):zone['zone_air_inlet_node_or_nodelist_name'],('zone','air'):zone['zone_air_node_name'],('zone','return'):zone['zone_return_air_node_or_nodelist_name'],
          ('mixer','in'):mixer['nodes'][0]['inlet_node_name'],('mixer','out'):mixer['outlet_node_name']}
        assert len(splitter['nodes'])==len(mixer['nodes'])==1
        assert projected=={(r['owner'],r['field']):r['target'] for r in FIXTURE['references']}
        print(f'PASS {len(projected)} references compared with actual converted epJSON')
    print(f'PASS baseline, independent rename and {len(names)} refusal cases')
if __name__ == '__main__': main()
