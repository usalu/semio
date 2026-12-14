import json
from pathlib import Path
import ifcopenshell
root = Path(__file__).parent
cases = json.loads((root / '🗑️generated/part21-record-grammar.vectors.json').read_text())['cases']
header = "ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');FILE_NAME('fixture','2026-01-01T00:00:00',(),(),'semio','semio','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;"
model = ifcopenshell.file.from_string(header + ''.join(case['record'] for case in cases) + 'ENDSEC;END-ISO-10303-21;')
point = model.by_id(1)
prop = model.by_id(7)
assert point.is_a() == 'IfcCartesianPoint' and tuple(point.Coordinates) == (1., 2., 3.)
assert prop.is_a() == 'IfcPropertySingleValue' and prop.Name == 'Name'
assert prop.NominalValue.is_a() == 'IfcLengthMeasure' and prop.NominalValue.wrappedValue == 1.5
print('IfcOpenShell parsed both record fixtures with authored IDs and expected values')
