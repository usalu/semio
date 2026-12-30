"""🔎 Check the proven draw-through EnergyPlus object's emitted fields against its pinned schema."""
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUNTIME = HERE / '🗑️generated/energyplus-oracle/runtime'
CASE = HERE / '🗑️generated/central-air-ep252-7a6a46b93036/on/case.idf'
OUT = HERE / '🗑️generated/central-air-conversion'
KINDS = ('AirLoopHVAC','BranchList','Branch','Fan:ConstantVolume','Coil:Heating:Electric',
    'SetpointManager:Scheduled','SetpointManager:MixedAir','AirLoopHVAC:SupplyPath',
    'AirLoopHVAC:ZoneSplitter','AirLoopHVAC:ReturnPath','AirLoopHVAC:ZoneMixer',
    'AirTerminal:SingleDuct:ConstantVolume:NoReheat','ZoneHVAC:AirDistributionUnit',
    'ZoneHVAC:EquipmentConnections','ZoneHVAC:EquipmentList',
    'AvailabilityManager:Scheduled','AvailabilityManagerAssignmentList',
    'ScheduleTypeLimits','Schedule:Constant')

def main():
    assert CASE.is_file(), f'missing prior simulator fixture {CASE}'
    OUT.mkdir(parents=True,exist_ok=True)
    result=subprocess.run([str(RUNTIME/'energyplus'),'--convert-only','--output-directory',str(OUT),str(CASE)],capture_output=True,text=True)
    assert result.returncode==0,(result.stdout,result.stderr)
    converted=OUT/'case.epJSON'
    assert converted.is_file(),list(OUT.iterdir())
    document=json.loads(converted.read_text(encoding='utf-8'))
    schema=json.loads((RUNTIME/'Energy+.schema.epJSON').read_text(encoding='utf-8'))
    for kind in KINDS:
        assert kind in document and document[kind],f'missing {kind}'
        spec=schema['properties'][kind]
        entry=next(iter(spec['patternProperties'].values()))
        allowed=entry.get('properties',{})
        for name,obj in document[kind].items():
            extra=set(obj)-set(allowed)
            assert not extra,(kind,name,'unknown fields',extra)
            assert set(entry.get('required',[]))<=set(obj),(kind,name,'missing required',entry.get('required'))
            for field,value in obj.items():
                prop=allowed[field]
                if isinstance(value,list) and isinstance(prop.get('items'),dict):
                    item=prop['items']
                    for row in value:
                        assert not (set(row)-set(item.get('properties',{}))),(kind,name,field,'unknown extension')
                        assert set(item.get('required',[]))<=set(row),(kind,name,field,'missing extension')
            print(kind,name,','.join(obj.keys()))
    print('PASS: converter output fields and required members agree with bundled schema; full JSON Schema validation not performed')

if __name__=='__main__':
    main()
