"""🔎 Generate and check the unpublished CAV IDF dictionary additions against EnergyPlus 25.2."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
SCHEMA = HERE / '🗑️generated/energyplus-oracle/runtime/Energy+.schema.epJSON'
CASE = HERE / '🗑️generated/central-air-ep252-7a6a46b93036/on/case.idf'
CONVERTED = HERE / '🗑️generated/central-air-conversion/case.epJSON'
DICTIONARY = Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/⚡️idf/📚️.rs')
KINDS = ('AirLoopHVAC','BranchList','Branch','Fan:ConstantVolume','Coil:Heating:Electric',
    'SetpointManager:Scheduled','SetpointManager:MixedAir','AirLoopHVAC:SupplyPath',
    'AirLoopHVAC:ZoneSplitter','AirLoopHVAC:ReturnPath','AirLoopHVAC:ZoneMixer',
    'AirTerminal:SingleDuct:ConstantVolume:NoReheat','ZoneHVAC:AirDistributionUnit',
    'AvailabilityManager:Scheduled','AvailabilityManagerAssignmentList')

def values(schema):
    result=[]
    if isinstance(schema,dict):
        for value in schema.get('enum',[]):
            if isinstance(value,str) and value not in result:
                result.append(value)
        for variant in schema.get('anyOf',[]) + schema.get('oneOf',[]):
            for value in values(variant):
                if value not in result:
                    result.append(value)
    return result

def main():
    schema=json.loads(SCHEMA.read_text())['properties']
    document=json.loads(CONVERTED.read_text())
    source=(ROOT / DICTIONARY).read_text()
    anchor='pub const DICTIONARY: &[IdfObject] = &['
    assert source.count(anchor)==1
    specs={}
    additions=[]
    for kind in KINDS:
        assert ('kind: '+json.dumps(kind)) not in source, kind
        spec=schema[kind]
        legacy=spec['legacy_idd']
        entry=next(iter(spec['patternProperties'].values()))
        properties=entry.get('properties',{})
        extension=legacy.get('extension','')
        ext_props=properties.get(extension,{}).get('items',{}).get('properties',{})
        def make_field(name, extended=False):
            info=legacy['field_info'][name]
            prop=(ext_props if extended else properties).get(name,{})
            choices=values(prop)
            return {'name':name,'numeric':info['field_type']=='n','choices':choices}
        fixed=[make_field(name) for name in legacy['fields']]
        extended=[make_field(name,True) for name in legacy.get('extensibles',[])]
        specs[kind]=(fixed,extension,extended)
        def fields(rows):
            return ', '.join('IdfField { name: %s, numeric: %s, choices: &[%s] }' % (
                json.dumps(row['name']),str(row['numeric']).lower(),', '.join(map(json.dumps,row['choices']))) for row in rows)
        additions.append('    IdfObject { kind: %s, fields: &[%s], extension: %s, extensibles: &[%s] },' % (
            json.dumps(kind),fields(fixed),json.dumps(extension),fields(extended)))
    patch='*** Begin Patch\n*** Update File: '+str(DICTIONARY)+'\n@@\n '+anchor+'\n'+'\n'.join('+'+line for line in additions)+'\n*** End Patch\n'
    (HERE/'central-air-cav-dictionary.patch').write_text(patch)
    records={}
    raw='\n'.join(line.split('!',1)[0] for line in CASE.read_text().splitlines())
    for chunk in raw.split(';'):
        parts=[x.strip() for x in chunk.split(',')]
        if len(parts)>1 and parts[0] in KINDS:
            records[(parts[0],parts[1].casefold())]=parts[1:]
    def same(a,b):
        if a.casefold()==b.casefold(): return True
        try: return float(a)==float(b)
        except ValueError: return False
    checked=0
    for kind,(fixed,extension,extended) in specs.items():
        assert kind in document
        for name,obj in document[kind].items():
            expected=records[(kind,name.casefold())]
            actual=[str(name if f['name']=='name' else obj.get(f['name'],'')) for f in fixed]
            if extension:
                for row in obj.get(extension,[]):
                    actual.extend(str(row.get(f['name'],'')) for f in extended)
            while actual and actual[-1]=='': actual.pop()
            while expected and expected[-1]=='': expected.pop()
            assert len(actual)==len(expected) and all(same(a,b) for a,b in zip(actual,expected)), (kind,name,actual,expected)
            checked+=1
    limits=document['ScheduleTypeLimits']['Central Supply Temperature Limits']
    assert limits=={'lower_limit_value':12.0,'upper_limit_value':36.0,'numeric_type':'Continuous','unit_type':'Temperature'}, limits
    schedule=document['Schedule:Constant']['Central Supply Temperature']
    assert schedule['hourly_value']==32.0 and schedule['schedule_type_limits_name']=='Central Supply Temperature Limits'
    assert document['SetpointManager:Scheduled']['Central Supply Setpoint']['schedule_name']=='Central Supply Temperature'
    print(f'PASS: {len(specs)} dictionary entries and {checked} converted fixture records match positional fields and extensible groups; bounded schedule and control preserved')

if __name__=='__main__': main()
