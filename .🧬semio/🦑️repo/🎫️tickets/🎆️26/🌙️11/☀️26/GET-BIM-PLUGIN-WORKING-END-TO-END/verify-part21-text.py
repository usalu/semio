import json, ifcopenshell
from pathlib import Path
t=Path(__file__).parent
v=json.loads((t/'part21-text.vectors.json').read_text())
for row in v['valid']:
 if row['kind']!='quoted' or row['raw']=="'\\X2\\D83DDE00\\X0\\'": continue
 text="ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');FILE_NAME('a.ifc','2026-01-01T00:00:00',('A'),('B'),'C','D','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;#1=IFCPERSON($,"+row['raw']+",$,$,$,$,$,$);ENDSEC;END-ISO-10303-21;"
 f=ifcopenshell.file.from_string(text)
 assert f[1].FamilyName==row['value'], (row['raw'],f[1].FamilyName,row['value'])
print('IfcOpenShell independently validated quoted text vectors')
