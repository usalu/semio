"""🚪 Independent EnergyPlus 25.2 opaque-door partition fixture."""

import json
import os
import re
import sqlite3
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE_RELATIVE = Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/⚡️idf/🧪️tests/1ZoneUncontrolled.idf')
BASE = next((parent / BASE_RELATIVE for parent in HERE.parents if (parent / BASE_RELATIVE).is_file()), None)
RUNTIME = HERE / '🗑️generated/energyplus-oracle/runtime' / ('energyplus.exe' if os.name == 'nt' else 'energyplus')
OUTPUT = HERE / '🗑️generated/door-energyplus'
FIXTURE = json.loads((HERE / 'door-exterior-thermal.fixture.json').read_text(encoding='utf-8'))

CONTROLS = '''
ScheduleTypeLimits,Door Any;
Schedule:Constant,Door On,Door Any,1;
Schedule:Constant,Door Heating Type,Door Any,1;
Schedule:Constant,Door Zone Setpoint,Door Any,20;
ZoneControl:Thermostat,Door Thermostat,ZONE ONE,Door Heating Type,ThermostatSetpoint:SingleHeating,Door Heating Setpoint;
ThermostatSetpoint:SingleHeating,Door Heating Setpoint,Door Zone Setpoint;
ZoneHVAC:EquipmentConnections,ZONE ONE,Door Equipment,Door Supply,,Door Air,Door Return;
ZoneHVAC:EquipmentList,Door Equipment,SequentialLoad,ZoneHVAC:IdealLoadsAirSystem,Door Ideal,1,1;
ZoneHVAC:IdealLoadsAirSystem,Door Ideal,Door On,Door Supply;
Output:SQLite,SimpleAndTabular;
Output:Surfaces:List,Details;
Output:Variable,*,Surface Inside Face Conduction Heat Transfer Rate,Timestep;
Output:Variable,*,Surface Inside Face Temperature,Timestep;
Output:Variable,*,Surface Outside Face Temperature,Timestep;
Output:Variable,*,Zone Mean Air Temperature,Timestep;
'''
def door_record(construction):
    points = ", ".join(",".join(map(str, point)) for point in FIXTURE["doorRingM"])
    return f"FenestrationSurface:Detailed,Reference Door,Door,{construction},Zn001:Wall001,,0.5,,1,4,{points};"


def different_assembly():
    resistance = FIXTURE["doorResistanceM2KW"]
    return f"Material:NoMass,Door Insulation,MediumRough,{resistance},0.9,0.7,0.7;\nConstruction,Reference Door Assembly,Door Insulation;\n" + door_record("Reference Door Assembly")


def one(pattern, replacement, text):
    result, count = re.subn(pattern, replacement, text, flags=re.I | re.M | re.S)
    if count != 1:
        raise ValueError(f'expected one match for {pattern}: {count}')
    return result

def main():
    version = subprocess.run([str(RUNTIME), '--version'], capture_output=True, text=True, check=True)
    assert '25.2.0' in version.stdout + version.stderr
    if BASE is None:
        raise FileNotFoundError(f'authorized fixture not found: {BASE_RELATIVE}')
    text = BASE.read_text(encoding='utf-8')
    text = one(r'^\s*SimulationControl\s*,.*?;', '\nSimulationControl,No,No,No,Yes,No,No,1;', text)
    text = one(r'^\s*SurfaceConvectionAlgorithm:Inside\s*,.*?;', '\nSurfaceConvectionAlgorithm:Inside,Simple;', text)
    text = one(r'^\s*SurfaceConvectionAlgorithm:Outside\s*,.*?;', '\nSurfaceConvectionAlgorithm:Outside,SimpleCombined;', text)
    text = text + '\n' + CONTROLS.replace('Door Zone Setpoint,Door Any,20', f'Door Zone Setpoint,Door Any,{FIXTURE["zoneSetpointC"]}')
    OUTPUT.mkdir(parents=True, exist_ok=True)
    results = {}
    for case, addition in (('wall', ''), ('door', door_record('R13WALL')), ('door-distinct', different_assembly())):
        directory = OUTPUT / case
        directory.mkdir(exist_ok=True)
        source = directory / 'case.idf'
        source.write_text(text + addition, encoding='utf-8')
        result = subprocess.run([str(RUNTIME), '--output-directory', str(directory), str(source)], capture_output=True, text=True)
        errors = (directory / 'eplusout.err').read_text(encoding='utf-8', errors='replace')
        if result.returncode or re.search(r'\*\*\s*(?:Severe|Fatal)\s*\*\*', errors, flags=re.I):
            raise RuntimeError(f'{case} failed: {directory}\n{result.stderr}\n{errors}')
        with sqlite3.connect(directory / 'eplusout.sql') as db:
            surfaces = db.execute("SELECT SurfaceIndex,SurfaceName,ClassName,Area,GrossArea,BaseSurfaceIndex,ConstructionIndex FROM Surfaces WHERE upper(SurfaceName) in ('ZN001:WALL001','REFERENCE DOOR')").fetchall()
            sql = """SELECT t.Hour,t.Minute,d.KeyValue,d.Name,r.Value
                FROM ReportData r JOIN ReportDataDictionary d USING (ReportDataDictionaryIndex)
                JOIN Time t USING (TimeIndex) WHERE t.WarmupFlag=0 AND d.ReportingFrequency='Zone Timestep'
                AND t.Month=12 AND t.Day=21 AND t.Hour>=23
                AND upper(d.KeyValue) IN ('ZONE ONE','ZN001:WALL001','REFERENCE DOOR')
                AND d.Name IN ('Surface Inside Face Conduction Heat Transfer Rate', 'Surface Inside Face Temperature','Surface Outside Face Temperature','Zone Mean Air Temperature')
                ORDER BY t.Hour,t.Minute"""
            samples = {}
            for hour,minute,key,name,value in db.execute(sql):
                row = samples.setdefault((hour,minute), {})
                assert (key,name) not in row, (case,hour,minute,key,name)
                row[(key,name)] = value
            assert len(samples) >= 4, (case,'missing winter samples',len(samples))
            results[case] = (surfaces, dict(list(samples.items())[-4:]))
    wall_surfaces, wall_samples = results['wall']
    door_surfaces, door_samples = results['door']
    assert len(wall_surfaces) == 1 and len(door_surfaces) == 2
    plain = wall_surfaces[0]
    host = next(row for row in door_surfaces if row[1] == 'ZN001:WALL001')
    door = next(row for row in door_surfaces if row[1] == 'REFERENCE DOOR')
    area = FIXTURE['wallWidthM'] * FIXTURE['wallHeightM']
    door_area = abs(sum(a[0]*b[2] - b[0]*a[2] for a,b in zip(FIXTURE['doorRingM'], FIXTURE['doorRingM'][1:] + FIXTURE['doorRingM'][:1]))) / 2
    assert plain[2] == host[2] == 'Wall' and door[2] == 'Door'
    assert door[5] == host[0] and plain[6] == host[6] == door[6]
    unlike_surfaces, unlike_samples = results['door-distinct']
    unlike_host = next(row for row in unlike_surfaces if row[1] == 'ZN001:WALL001')
    unlike_door = next(row for row in unlike_surfaces if row[1] == 'REFERENCE DOOR')
    assert unlike_door[5] == unlike_host[0] and unlike_door[6] != unlike_host[6]
    assert unlike_host[3:5] == host[3:5] and unlike_door[3:5] == door[3:5]
    for actual, expected in ((plain[3],area),(plain[4],area),(host[3],area-door_area),(host[4],area),(door[3],door_area),(door[4],door_area)):
        assert abs(actual-expected) < 1e-8, (actual,expected)
    assert wall_samples.keys() == door_samples.keys() == unlike_samples.keys()
    resistance = FIXTURE['wallResistanceM2KW']
    other_resistance = FIXTURE['doorResistanceM2KW']
    baseline_values = []
    split_values = []
    def face(row, key):
        return (row[(key,'Surface Inside Face Conduction Heat Transfer Rate')],
                row[(key,'Surface Inside Face Temperature')]-row[(key,'Surface Outside Face Temperature')])
    for stamp in wall_samples:
        baseline, delta0 = face(wall_samples[stamp], 'ZN001:WALL001')
        part, delta1 = face(door_samples[stamp], 'ZN001:WALL001')
        opening, delta2 = face(door_samples[stamp], 'REFERENCE DOOR')
        for q,a,dt in ((baseline,area,delta0),(part,area-door_area,delta1),(opening,door_area,delta2)):
            assert q < 0 and dt > 0 and abs(q + a * dt / resistance) < 0.1, (stamp,q,a,dt)
        baseline_values.append(baseline)
        split_values.append(part + opening)
        bound = ((area-door_area)*abs(delta1-delta0)+door_area*abs(delta2-delta0))/resistance+0.3
        difference = part + opening - baseline
        assert abs(difference) <= bound, (stamp,difference,bound)
        unlike_part, delta3 = face(unlike_samples[stamp], 'ZN001:WALL001')
        unlike_opening, delta4 = face(unlike_samples[stamp], 'REFERENCE DOOR')
        assert delta3 > 0 and delta4 > 0
        assert abs(unlike_part + (area-door_area) * delta3 / resistance) < 0.1
        assert abs(unlike_opening + door_area * delta4 / other_resistance) < 0.1
        assert abs(unlike_opening + door_area * delta4 / resistance) > 10
        for row in (wall_samples[stamp], door_samples[stamp], unlike_samples[stamp]):
            assert abs(row[('ZONE ONE','Zone Mean Air Temperature')] - FIXTURE['zoneSetpointC']) < 0.01
        print(f'{stamp}: distinct host={unlike_part:.9f} W, door={unlike_opening:.9f} W, split={unlike_part+unlike_opening:.9f} W')
        print(f'{stamp}: wall={baseline:.9f} W, split={part+opening:.9f} W, difference={difference:.9f} W, bound={bound:.9f} W')
    assert max(baseline_values)-min(baseline_values) < 0.01, 'baseline is not steady'
    assert max(split_values)-min(split_values) < 0.01, 'split is not steady'
    print(f'PASS: host {area:.5f} m² = {host[3]:.5f} + {door[3]:.5f} m²; matched construction and parent; {len(wall_samples)} steady winter samples')

if __name__ == '__main__':
    main()
