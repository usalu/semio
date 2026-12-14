import ifcopenshell, math, struct
vals=['0.1','-2.5E+1','-0.','1.23456789012345678901234567890123456789','1'+('2'*300)+'.E-300']
header="ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');FILE_NAME('a.ifc','2026-01-01T00:00:00',('A'),('B'),'C','D','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;"
rows=''.join('#%d=IFCCARTESIANPOINT((%s,0.,0.));'%(i+1,x) for i,x in enumerate(vals))
f=ifcopenshell.file.from_string(header+rows+'ENDSEC;END-ISO-10303-21;')
for i,raw in enumerate(vals):
 actual=f[i+1].Coordinates[0]; expected=float(raw)
 assert math.isfinite(actual) and struct.pack('>d',actual)==struct.pack('>d',expected),(raw,actual,expected)
print('IfcOpenShell finite reals agree bitwise for',len(vals),'independent cases')
