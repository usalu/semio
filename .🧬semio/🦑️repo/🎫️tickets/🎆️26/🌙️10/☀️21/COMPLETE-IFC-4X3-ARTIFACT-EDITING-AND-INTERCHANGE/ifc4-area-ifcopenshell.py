import sys,json
sys.path.insert(0,sys.argv[1])
import ifcopenshell,ifcopenshell.util.unit as u
f=ifcopenshell.open(sys.argv[2]); p=f.by_id(1196); project=f.by_id(192); unit=f.by_id(9)
assert p.is_a('IfcPropertySingleValue') and p.NominalValue.is_a('IfcAreaMeasure') and p.NominalValue.wrappedValue==0.09 and p.Unit is None
assert project.UnitsInContext.id()==12 and unit in project.UnitsInContext.Units and unit.UnitType=='AREAUNIT' and unit.Name=='SQUARE_METRE' and unit.Prefix is None
print(json.dumps({'property':p.id(),'wrapper':p.NominalValue.is_a(),'value':p.NominalValue.wrappedValue,'project':project.id(),'unit':unit.id(),'unitName':unit.Name,'milliSquareMetreConvert':u.convert(1,'MILLI','SQUARE_METRE',None,'SQUARE_METRE'),'note':'convert() result; calculate_unit_scale() uses an unsquared prefix'}))
