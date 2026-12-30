import json, pathlib, re
b = pathlib.Path('✏️s/🔌️plugins/🔋️energy')
a = b / '🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/⚡️model'
schema = json.loads((a/'🔣️.json').read_text())
ts = (a/'🟦️.ts').read_text()
rust = (b/'🔨️modules/⚡️simulation/⚙️engine/🔋️model/🌬️air-system-design/🦀️.rs').read_text()
model = (b/'🔨️modules/⚡️simulation/⚙️engine/🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs').read_text()
expected = set(schema['$defs']['AirSystemDesign']['required'])
typescript = set(re.findall(r'(?:^|;)([a-z][a-z0-9_]*):', re.search(r'export interface EnergyAirSystemDesign\{([^}]*)\}',ts).group(1)))
fields = set(re.findall(r'pub ([a-z][a-z0-9_]*):', re.search(r'pub struct AirSystemDesign \{([^}]*)\}',rust).group(1)))
assert expected == typescript == fields, (expected,typescript,fields)
assert 'air_system_designs' in schema['required'] and 'air_system_designs:EnergyAirSystemDesign[]' in ts and 'pub air_system_designs: Vec<AirSystemDesign>' in model
assert set(schema['$defs']['AirSystemDesign']['properties']) == expected
print('JSON, TypeScript and Rust agree on',len(expected),'central-air design fields and model collection')
