"""🔎 Test detached central-air atomic merge using the independently converted 25.2 reference."""
import copy,json,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
GEN=HERE/'🗑️generated'
SOURCE=GEN/'central-air-conversion/case.epJSON'
OUT=GEN/'central-air-atomic-merge'
KINDS=('AirLoopHVAC','BranchList','Branch','Fan:ConstantVolume','Coil:Heating:Electric','SetpointManager:Scheduled','SetpointManager:MixedAir','AirLoopHVAC:SupplyPath','AirLoopHVAC:ZoneSplitter','AirLoopHVAC:ReturnPath','AirLoopHVAC:ZoneMixer','AirTerminal:SingleDuct:ConstantVolume:NoReheat','ZoneHVAC:AirDistributionUnit','ZoneHVAC:EquipmentConnections','ZoneHVAC:EquipmentList','AvailabilityManager:Scheduled','AvailabilityManagerAssignmentList')

def merge(original,rows,exclusive=True,disjoint=True):
    if not exclusive or not disjoint: raise ValueError('cav-preflight')
    out=copy.deepcopy(original)
    schedule=out['Schedule:Constant']['Central Supply Temperature']
    if schedule['hourly_value']!=32: raise ValueError('cav-schedule-mismatch')
    for row in out.get('ZoneHVAC:EquipmentConnections',{}).values():
        if row.get('zone_name','').casefold()=='zone one': raise ValueError('cav-zone-owned')
    for kind,name,row in rows:
        if not name or not name.isascii(): raise ValueError('cav-name')
        slot=out.setdefault(kind,{})
        same=kind=='Schedule:Constant' and name=='Central Supply Temperature'
        if any(key.lower()==name.lower() for key in slot) and not same: raise ValueError('cav-name-collision')
        if same and row.get('hourly_value')!=32: raise ValueError('cav-schedule-mismatch')
        slot[name]=copy.deepcopy(row)
    return out

def main():
    reference=json.loads(SOURCE.read_text())
    original=copy.deepcopy(reference)
    rows=[]
    for kind in KINDS:
        for name,value in original.pop(kind).items(): rows.append((kind,name,value))
    name='Central Supply Temperature Limits'
    rows.append(('ScheduleTypeLimits',name,original['ScheduleTypeLimits'].pop(name)))
    name='Central Supply Temperature'
    scheduled=copy.deepcopy(original['Schedule:Constant'][name]);scheduled['schedule_type_limits_name']='Central Any Number'
    rows.append(('Schedule:Constant',name,original['Schedule:Constant'][name]));original['Schedule:Constant'][name]=scheduled
    before=copy.deepcopy(original);result=merge(original,rows)
    assert original==before and result==reference
    def refuses(mut,extra,reason):
        source=copy.deepcopy(original); mut(source)
        snapshot=copy.deepcopy(source)
        try: merge(source,rows,**extra)
        except (ValueError,KeyError) as err: assert reason in str(err),(reason,err)
        else: raise AssertionError(reason)
        assert source==snapshot
    refuses(lambda x:None,{'exclusive':False},'cav-preflight')
    refuses(lambda x:None,{'disjoint':False},'cav-preflight')
    refuses(lambda x:x['Schedule:Constant']['Central Supply Temperature'].update(hourly_value=31),{},'cav-schedule-mismatch')
    refuses(lambda x:x.setdefault('ZoneHVAC:EquipmentConnections',{}).update({'existing':{'zone_name':'zone one'}}),{},'cav-zone-owned')
    refuses(lambda x:x.setdefault('AirLoopHVAC',{}).update({'central loop':{}}),{},'cav-name-collision')
    OUT.mkdir(exist_ok=True,parents=True)
    (OUT/'case.epJSON').write_text(json.dumps(result,indent=2))
    runtime=GEN/'energyplus-oracle/runtime/energyplus'
    run=subprocess.run([str(runtime),'--convert-only','--output-directory',str(OUT),str(OUT/'case.epJSON')],capture_output=True,text=True)
    assert run.returncode==0,(run.stdout,run.stderr)
    assert (OUT/'case.idf').is_file()
    print('PASS: reference merge, five atomic refusals, exact JSON result, 25.2 epJSON-to-IDF converter')

if __name__=='__main__': main()
