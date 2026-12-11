from pathlib import Path
import json
base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema')
pv={'type':'object','additionalProperties':False,'required':['meanPeakPowerKw','performanceFactor','planeIrradiationKwhM2'],'properties':{'meanPeakPowerKw':{'type':'number'},'performanceFactor':{'type':'number'},'planeIrradiationKwhM2':{'type':'array','items':{'type':'number'},'minItems':12,'maxItems':12}}}
for p in [base/'🔣️.json',base/'📸️snapshot/🔣️.json']:
 d=json.loads(p.read_text()); n=[0]
 def visit(x):
  if isinstance(x,dict):
   props=x.get('properties',{})
   if 'pvAreaM2' in props and 'solarThermalKwhA' in props:
    props['pvMonthly']={'oneOf':[{'$ref':'#/$defs/PvMonthlyEvidence'} if '$defs' in d else pv,{'type':'null'}],'default':None};n[0]+=1
   for v in x.values():visit(v)
  elif isinstance(x,list):
   for v in x:visit(v)
 visit(d)
 if '$defs' in d:d['$defs']['PvMonthlyEvidence']=pv
 assert n[0];p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
p=base/'📸️snapshot/🟦️.ts';s=p.read_text();s=s.replace('renewables: { pvAreaM2: number; pvEfficiency: number; solarThermalKwhA: number; };','renewables: Renewables;').replace('  solarThermalKwhA: number;\n}', '  solarThermalKwhA: number;\n  pvMonthly: PvMonthlyEvidence | null;\n}',1)
s=s.replace('export interface Renewables {','export interface PvMonthlyEvidence {\n  meanPeakPowerKw: number;\n  performanceFactor: number;\n  planeIrradiationKwhM2: number[];\n}\n\nexport interface Renewables {',1)
start=s.index('renewables: normWireRequired(');end=s.index(', climate: normWireRequired(',start);s=s[:start]+'renewables: normWireRequired(normWireRef(() => parseRenewables))'+s[end:]
s=s.replace('solarThermalKwhA: normWireRequired(normWireNumber) });','solarThermalKwhA: normWireRequired(normWireNumber), pvMonthly: normWireDefault(normWireNullable(normWireRef(() => parsePvMonthlyEvidence)), () => null) });',1)
s+='\nexport const parsePvMonthlyEvidence: NormWireReader<PvMonthlyEvidence> = normWireObject<PvMonthlyEvidence>({ meanPeakPowerKw: normWireRequired(normWireNumber), performanceFactor: normWireRequired(normWireNumber), planeIrradiationKwhM2: normWireRequired(normWireArray(normWireNumber, 12, 12)) });\n';p.write_text(s)
for p in [base/'🔗️.graphql',base/'📸️snapshot/🔗️.graphql']:
 s=p.read_text();s=s.replace('type Renewables {','type PvMonthlyEvidence {\n  meanPeakPowerKw: Float! @state(class: ARTIFACT)\n  performanceFactor: Float! @state(class: ARTIFACT)\n  planeIrradiationKwhM2: [Float!]! @state(class: ARTIFACT)\n}\n\ntype Renewables {',1);s=s.replace('  solarThermalKwhA: Float! @state(class: ARTIFACT)','  solarThermalKwhA: Float! @state(class: ARTIFACT)\n  pvMonthly: PvMonthlyEvidence @state(class: ARTIFACT)',1);p.write_text(s)
for p in [base/'🛰️.proto',base/'📸️snapshot/🛰️.proto']:
 s=p.read_text();s=s.replace('message Renewables {','message PvMonthlyEvidence {\n  double mean_peak_power_kw = 1;\n  double performance_factor = 2;\n  repeated double plane_irradiation_kwh_m2 = 3;\n}\n\nmessage Renewables {',1);s=s.replace('  double solar_thermal_kwh_a = 3;','  double solar_thermal_kwh_a = 3;\n  // @state artifact\n  PvMonthlyEvidence pv_monthly = 4;',1);p.write_text(s)
