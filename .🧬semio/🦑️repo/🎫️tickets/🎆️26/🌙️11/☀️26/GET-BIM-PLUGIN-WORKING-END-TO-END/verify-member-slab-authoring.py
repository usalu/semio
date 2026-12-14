import ifcopenshell,json,sys,os
t=sys.argv[1]
caps=json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]
expected=[(5342,"IfcColumn","c-b-support",[("Phase","Existing")]),(5345,"IfcBeam","bm-b-support",[("Phase","Existing")]),(5348,"IfcSlab","sl-a",[("DerivedRows","Pset_SlabCommon.ThermalTransmittance")]),(5352,"IfcSlab","sl-b",[("Phase","Existing"),("DerivedRows","Pset_SlabCommon.ThermalTransmittance")]),(5355,"IfcSlab","sl-g",[("DerivedRows","Pset_SlabCommon.ThermalTransmittance")]),(5358,"IfcSlab","sl-u",[("DerivedRows","Pset_SlabCommon.ThermalTransmittance")])]
for c in caps:
 m=ifcopenshell.open(os.path.join(t,c["path"]))
 for rid,kind,tag,properties in expected:
  r=m.by_id(rid); p=r.RelatingPropertyDefinition; o=r.RelatedObjects[0]
  assert p.Name=="Semio_Authoring" and o.is_a()==kind and o.Tag==tag
  assert [(v.Name,str(v.NominalValue.wrappedValue)) for v in p.HasProperties]==properties
 print(c["path"],"six authoring groups match")
