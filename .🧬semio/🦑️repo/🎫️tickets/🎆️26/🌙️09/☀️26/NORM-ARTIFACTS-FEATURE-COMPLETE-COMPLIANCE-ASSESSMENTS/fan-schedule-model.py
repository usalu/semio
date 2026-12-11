from pathlib import Path
import json
base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any')
schema=base/'🧬️schema'
def edit(p,a,b):
 s=p.read_text(); assert a in s, str(p); p.write_text(s.replace(a,b))
p=schema/'📸️snapshot/🦀️.rs'
s=p.read_text(); marker='/// 🧱 DIN V 18599-2 thermal mass class'
enum='''/// 🌬️ Explicit DIN V 18599-10:2018 ventilation operating schedule.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]\n#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]\n#[value(rename_all = "camelCase")]\npub enum FanOperatingSchedule {\n    IndividualOffice2018,\n    GroupOffice2018,\n    ClassroomOrKindergarten2018,\n}\n\n'''
assert marker in s;s=s.replace(marker,enum+marker,1);s=s.replace('    pub c_wirk_wh_m2k: f64,\n}', '    pub c_wirk_wh_m2k: f64,\n    #[value(default)]\n    #[cfg_attr(any(test, feature = "test-support"), serde(default))]\n    pub fan_schedule: Option<FanOperatingSchedule>,\n}',1);s=s.replace('                c_wirk_wh_m2k: 90.0,','                c_wirk_wh_m2k: 90.0,\n                fan_schedule: None,');p.write_text(s)
values=['individualOffice2018','groupOffice2018','classroomOrKindergarten2018']
for p in [schema/'🔣️.json',schema/'📸️snapshot/🔣️.json']:
 s=p.read_text(); start=s.index('"cWirkWhM2k": {'); end=s.index('\n        }',start)+len('\n        }') if '📸️snapshot' in str(p) else s.index('\n          }',start)+len('\n          }'); indent='        ' if '📸️snapshot' in str(p) else '          '; s=s[:end]+',\n'+indent+'"fanSchedule": {\n'+indent+'  "type": ["string", "null"],\n'+indent+'  "enum": ["individualOffice2018", "groupOffice2018", "classroomOrKindergarten2018", null],\n'+indent+'  "default": null\n'+indent+'}'+s[end:];json.loads(s);p.write_text(s)
p=schema/'📸️snapshot/🟦️.ts';s=p.read_text();s=s.replace('  cWirkWhM2k: number;\n}', '  cWirkWhM2k: number;\n  fanSchedule: FanOperatingSchedule | null;\n}',1);s=s.replace('export type ThermalMassClass =', 'export type FanOperatingSchedule = "individualOffice2018" | "groupOffice2018" | "classroomOrKindergarten2018";\n\nexport type ThermalMassClass =',1);s=s.replace('cWirkWhM2k: normWireDefault(normWireNumber, () => 0) });','cWirkWhM2k: normWireDefault(normWireNumber, () => 0), fanSchedule: normWireDefault(normWireNullable(normWireRef(() => parseFanOperatingSchedule)), () => null) });',1);s += '\nexport const parseFanOperatingSchedule: NormWireReader<FanOperatingSchedule> = normWireLiteral("individualOffice2018", "groupOffice2018", "classroomOrKindergarten2018");\n';p.write_text(s)
for p in [schema/'🔗️.graphql',schema/'📸️snapshot/🔗️.graphql']:
 edit(p,'  cWirkWhM2k: Float! @state(class: ARTIFACT)','  cWirkWhM2k: Float! @state(class: ARTIFACT)\n  fanSchedule: String @state(class: ARTIFACT)')
for p in [schema/'🛰️.proto',schema/'📸️snapshot/🛰️.proto']:
 edit(p,'  double lighting_power_wm2 = 11;','  double lighting_power_wm2 = 11;\n  // @state artifact\n  optional string fan_schedule = 14;')
