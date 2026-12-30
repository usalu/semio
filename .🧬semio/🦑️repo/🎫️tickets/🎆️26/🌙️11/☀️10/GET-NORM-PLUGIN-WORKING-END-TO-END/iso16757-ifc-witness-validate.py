"""🔎️ Validates the witness file with IfcOpenShell. Usage: repo tools exec --light uv -- run --offline --no-project --with ifcopenshell==0.8.4.post1 python <script>."""
import json
import os
from pathlib import Path
import subprocess
import sys

tickets = Path(__file__).resolve().parents[4]
ticket = next(tickets.glob('*26/*09/*26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS'))
root = ticket.parents[6]
output = next(Path(__file__).resolve().parent.glob('*generated'))/'iso16757-witness'
output.mkdir(parents=True, exist_ok=True)
fixture = json.loads((ticket / "iso16757-ifc-scalar-properties.json").read_text())
step = output/"scalar-properties.ifc"
import ifcopenshell
import ifcopenshell.validate
model = ifcopenshell.open(str(step))
assert model.schema == "IFC4"
assert len(model.by_type("IfcProject"))==1 and len(model.by_type("IfcProjectLibrary"))==1
assert len(model.by_type("IfcBuildingElementProxyType"))==2 and len(model.by_type("IfcGroup"))==1
assert any(organization.Identification == "manufacturer" for organization in model.by_type("IfcOrganization"))
result = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model,result,express_rules=True)
assert not result.statements,result.statements
actual = {product.Tag: {p.Name:p.NominalValue.wrappedValue for p in product.HasPropertySets[0].HasProperties}
          for product in model.by_type("IfcBuildingElementProxyType")}
expected = fixture["values"]
expected["probe-a"]["physical"] = fixture["rawDecimal"] * 0.001
expected["probe-a"]["area"] = 2.5
expected["probe-a"]["volume"] = 0.125
expected["probe-a"]["mass"] = 2.5
expected["probe-a"]["duration"] = 120.0
expected["probe-a"]["surface"] = -40.0
surface=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="surface")
assert surface.NominalValue.is_a()=="IfcThermodynamicTemperatureMeasure" and surface.Unit.Name=="DEGREE_CELSIUS"
assert actual == expected,(actual,expected)
physical = next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="physical")
assert physical.NominalValue.is_a()=="IfcLengthMeasure" and physical.Unit.Name=="METRE" and physical.Unit.UnitType=="LENGTHUNIT"
for name, measure, unit_type, unit_name in [("area", "IfcAreaMeasure", "AREAUNIT", "SQUARE_METRE"), ("volume", "IfcVolumeMeasure", "VOLUMEUNIT", "CUBIC_METRE")]:
    p=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name==name)
    assert p.NominalValue.is_a()==measure and p.Unit.UnitType==unit_type and p.Unit.Name==unit_name
mass=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="mass")
assert mass.NominalValue.is_a()=="IfcMassMeasure" and mass.Unit.UnitType=="MASSUNIT" and mass.Unit.Prefix=="KILO" and mass.Unit.Name=="GRAM"
duration=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="duration")
assert duration.NominalValue.is_a()=="IfcTimeMeasure" and duration.Unit.UnitType=="TIMEUNIT" and duration.Unit.Prefix is None and duration.Unit.Name=="SECOND"
roundtrip=output/"roundtrip.ifc"; model.write(str(roundtrip)); again=ifcopenshell.open(str(roundtrip))
for name, expected_value, unit_name in [("area",2.5,"SQUARE_METRE"),("volume",0.125,"CUBIC_METRE")]:
    p=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name==name)
    assert p.NominalValue.wrappedValue==expected_value and p.Unit.Name==unit_name
duration_again=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="duration")
assert duration_again.NominalValue.wrappedValue==120.0 and duration_again.Unit.Name=="SECOND"
mass_again=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="mass")
assert mass_again.NominalValue.wrappedValue==2.5 and mass_again.Unit.Prefix=="KILO" and mass_again.Unit.Name=="GRAM"
reread=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="physical")
assert reread.NominalValue.wrappedValue==physical.NominalValue.wrappedValue and reread.Unit.Name=="METRE"
references = model.by_type("IfcLibraryReference")
assert len(references)==1 and references[0].Identification==fixture["guid"],references
assert references[0].ReferencedLibrary.Name == fixture["dictionary"]
relationships = model.by_type("IfcExternalReferenceRelationship")
assert len(relationships)==2 and all(r.RelatingReference==references[0] and r.RelatedResourceObjects[0].Name=="sensors" for r in relationships)
assert not model.by_type("IfcPropertyTemplate")
print(f"[DEBUG] IfcOpenShell {ifcopenshell.__version__} validates full IFC4 projection, streamed/canonical bytes, length, area, volume, mass and duration units, product overrides and GUID links.")

references = model.by_type("IfcDocumentReference")
assert {r.Identification:(r.Location,r.ReferencedDocument.ElectronicFormat) for r in references} == {"manual-a":("https://example.invalid/manual.ifc","application/pdf"),"zeichnung-β":("https://example.invalid/zeichnen.svg","image/svg+xml")}
relations = model.by_type("IfcRelAssociatesDocument")
assert len(relations)==2 and all(len(r.RelatedObjects)==1 and r.RelatedObjects[0].is_a("IfcProjectLibrary") for r in relations)
reread_refs = again.by_type("IfcDocumentReference")
assert {r.Identification:(r.Location,r.ReferencedDocument.ElectronicFormat) for r in reread_refs} == {"manual-a":("https://example.invalid/manual.ifc","application/pdf"),"zeichnung-β":("https://example.invalid/zeichnen.svg","image/svg+xml")}
print("IfcOpenShell validated production projection document associations")
