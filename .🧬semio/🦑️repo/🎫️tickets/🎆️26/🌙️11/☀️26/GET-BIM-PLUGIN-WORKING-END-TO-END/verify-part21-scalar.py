import json, ifcopenshell
from decimal import Decimal
from pathlib import Path
ticket=Path(__file__).parent
v=json.loads((ticket/'part21-scalar.vectors.json').read_text())
for row in v['cases']:
 if row['kind']=='integer': assert int(row['raw'])==int(row['value'])
 if row['kind']=='reference': assert int(row['raw'][1:])==int(row['value'])
 if row['kind']=='real':
  raw=row['raw']; i,j=row['integer']; a,b=row['fraction']; exponent=row['exponent'] or 0
  reconstructed=Decimal(('-' if row['negative'] else '')+raw[i:j]+'.'+raw[a:b])*(Decimal(10)**exponent)
  assert Decimal(raw)==reconstructed
 if row['kind']=='enumeration': assert row['raw'][row['start']:row['end']]=='NOTDEFINED'
text="ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');FILE_NAME('a.ifc','2026-01-01T00:00:00',('A'),('B'),'C','D','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;#1=IFCCARTESIANPOINT((1.,-2.5E+1,3.));#2=IFCAXIS2PLACEMENT3D(#1,$,$);ENDSEC;END-ISO-10303-21;"
f=ifcopenshell.file.from_string(text)
assert tuple(f[1].Coordinates)==(1.,-25.,3.) and f[2].Location.id()==1 and f[2].Axis is None
print('scalar vectors validated; IfcOpenShell verified real, reference and unset')
