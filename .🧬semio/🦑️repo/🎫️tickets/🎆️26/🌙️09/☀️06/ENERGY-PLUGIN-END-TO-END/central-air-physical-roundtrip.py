"""🔎 Detached EnergyPlus converter comparison; native IDs are explicit out-of-band expectations."""
import copy,importlib.util,json,math,subprocess,sys
from pathlib import Path
HERE=Path(__file__).parent
GEN=HERE/'🗑️generated'
FIXTURE=json.loads((HERE/'central-air-physical-roundtrip.fixture.json').read_text())

def same(a,b):
    if isinstance(a,dict): return isinstance(b,dict) and set(a)<=set(b) and all(same(v,b[k]) for k,v in a.items())
    if isinstance(a,list): return isinstance(b,list) and len(a)==len(b) and all(same(x,y) for x,y in zip(a,b))
    if isinstance(a,str): return isinstance(b,str) and a.casefold()==b.casefold()
    if isinstance(a,(int,float)) and not isinstance(a,bool): return isinstance(b,(int,float)) and not isinstance(b,bool) and math.isfinite(b) and math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-10)
    return a==b

def compare(doc):
    for kind in FIXTURE['absentKinds']:
        if doc.get(kind): raise ValueError(f'unsupported {kind}')
    if any(k.startswith('Coil:Cooling:') and v for k,v in doc.items()): raise ValueError('unsupported cooling')
    for spec in FIXTURE['records']:
        rows=doc.get(spec['kind'],{})
        matches=[v for k,v in rows.items() if k.casefold()==spec['name'].casefold()]
        if len(matches)!=1: raise ValueError(f"missing or ambiguous {spec['kind']} {spec['name']}")
        for field,want in spec['checks'].items():
            if field not in matches[0] or not same(want,matches[0][field]): raise ValueError(f"mismatch {spec['kind']}.{field}")
    return True

def identities(candidate):
    if candidate!=FIXTURE['nativeIdentities']: raise ValueError('native identity mismatch')
    return True

def main():
    source=GEN/'central-air-conversion/case.epJSON'
    doc=json.loads(source.read_text())
    assert compare(doc) and identities(FIXTURE['nativeIdentities'])
    def refuses(mut):
        candidate=copy.deepcopy(doc);mut(candidate)
        try: compare(candidate)
        except ValueError: return
        raise AssertionError('unsafe comparator acceptance')
    refusals=[
      lambda d:d['Branch']['Central Main Branch']['components'].reverse(),
      lambda d:d['Branch']['Central Main Branch']['components'][0].update(component_object_type='Coil:Heating:Fuel'),
      lambda d:d['Fan:ConstantVolume']['Central Fan'].update(pressure_rise=301),
      lambda d:d['Fan:ConstantVolume']['Central Fan'].update(fan_total_efficiency=.5),
      lambda d:d['Coil:Heating:Electric']['Central Heater'].update(nominal_capacity=99999),
      lambda d:d['Coil:Heating:Electric'].clear(),
      lambda d:d['AirTerminal:SingleDuct:ConstantVolume:NoReheat']['Central Terminal'].update(maximum_air_flow_rate=.3),
      lambda d:d['SetpointManager:Scheduled']['Central Supply Setpoint'].update(schedule_name='Central Run Switch'),
      lambda d:d['ScheduleTypeLimits']['Central Supply Temperature Limits'].update(upper_limit_value=30),
      lambda d:d['AvailabilityManager:Scheduled']['Central Availability'].update(schedule_name='Central Always On'),
      lambda d:d.setdefault('Coil:Cooling:Water',{}).update({'unexpected':{}}),
      lambda d:d['AirLoopHVAC'].update({'CENTRAL LOOP':{}}),
      lambda d:d['AirLoopHVAC:ZoneSplitter']['Central Splitter']['nodes'][0].update(outlet_node_name='Broken node')]
    for test in refusals: refuses(test)
    for role in FIXTURE['nativeIdentities']:
        candidate=dict(FIXTURE['nativeIdentities']);candidate[role]+=1
        try: identities(candidate)
        except ValueError: pass
        else: raise AssertionError(f'undetected identity change {role}')
    runtime=GEN/'energyplus-oracle/runtime/energyplus'
    out=GEN/'central-air-physical-roundtrip';first=out/'idf';second=out/'epjson'
    first.mkdir(parents=True,exist_ok=True);second.mkdir(parents=True,exist_ok=True)
    for source_path,destination in ((source,first),(first/'case.idf',second)):
        result=subprocess.run([str(runtime.resolve()),'--convert-only','--output-directory',str(destination.resolve()),str(source_path.resolve())],capture_output=True,text=True)
        if result.returncode: raise RuntimeError(f'EnergyPlus converter {result.returncode}: {result.stdout[-2000:]} {result.stderr[-2000:]}')
    converted=json.loads((second/'case.epJSON').read_text())
    assert compare(converted)
    print(f"PASS EnergyPlus epJSON→IDF→epJSON: {len(FIXTURE['records'])} typed records, {len(refusals)} graph/physics refusals, {len(FIXTURE['nativeIdentities'])} out-of-band identity mismatch checks")
    if '--simulate' in sys.argv:
        spec=importlib.util.spec_from_file_location('ep252_oracle',HERE/'central-air-ep252-oracle.py'); oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
        measurements=[]
        for name,model in (('idf',first/'case.idf'),('epjson',second/'case.epJSON')):
            folder=(out/('simulation-'+name)).resolve();folder.mkdir(parents=True,exist_ok=True)
            result=subprocess.run([str(runtime.resolve()),'--output-directory',str(folder),str(model.resolve())],cwd=folder,capture_output=True,text=True)
            errors=(folder/'eplusout.err').read_text() if (folder/'eplusout.err').exists() else ''
            if result.returncode or '** Severe  **' in errors or '**  Fatal  **' in errors: raise RuntimeError(f'{name} simulation failed: {errors[-3000:]}')
            rows=oracle.load_rows(folder/'eplusout.sql'); active,heated=oracle.check_on(rows,True); measurements.append((rows,active,heated))
        left,right=measurements
        assert left[1:]==right[1:] and left[0].keys()==right[0].keys()
        for index,row in left[0].items():
            assert row.keys()==right[0][index].keys()
            for key,number in row.items():
                assert math.isclose(number,right[0][index][key],rel_tol=1e-8,abs_tol=1e-8),(index,key,number,right[0][index][key])
        print(f'PASS both simulations: {left[1]} active and {left[2]} unsaturated samples; all {len(left[0])} detailed samples agree')
if __name__=='__main__': main()
