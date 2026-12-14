import ifcopenshell,ifcopenshell.util.element,json,sys,os
t=sys.argv[1]
caps=json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]
expected=[(5279,"o-g-kitchen-north"),(5282,"o-g-living"),(5285,"o-g-living-door"),(5289,"o-g-patio"),(5293,"o-g-wc-door"),(5296,"o-g-wc-north")]
rows=[]
for c in caps:
 m=ifcopenshell.open(os.path.join(t,c["path"]))
 actual=[]
 for rid,tag in expected:
  rel=m.by_id(rid); obj=rel.RelatedObjects[0]
  assert obj.Tag==tag and rel.RelatingPropertyDefinition.Name=="Semio_Authoring"
  sets=ifcopenshell.util.element.get_psets(obj); a=sets["Semio_Authoring"]
  actual.append((rid,obj.is_a(),tag,a.get("DerivedRows"),a.get("FlipHand")))
  if tag=="o-g-living":
   assert a["DerivedRows"]=="Pset_DoorWindowGlazingType.SolarHeatGainTransmittance"
   assert sets["Pset_WindowCommon"]["ThermalTransmittance"]==0.9
   assert sets["Pset_WindowCommon"]["GlazingAreaFraction"]==0.78
   assert sets["Pset_DoorWindowGlazingType"]["SolarHeatGainTransmittance"]==0.5
  if tag in ("o-g-patio","o-g-wc-door"): assert a["FlipHand"]=="true"
  if tag=="o-g-living-door": assert "FlipHand" not in a
 rows.append(actual)
assert rows[0]==rows[1], "held IFC4 captures differ"
print("captures agree:",json.dumps(rows[0]))
