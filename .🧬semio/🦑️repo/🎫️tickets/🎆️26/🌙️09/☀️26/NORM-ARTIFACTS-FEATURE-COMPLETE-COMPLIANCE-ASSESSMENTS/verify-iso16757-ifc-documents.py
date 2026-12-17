"""🏛️ Verify catalogue-level IFC4 document links with IfcOpenShell."""
import json
from pathlib import Path
import sys
import ifcopenshell
import ifcopenshell.guid
import ifcopenshell.validate

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
fixture = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").rglob("🏛️ifc/documents.json"))
rows = [v for v in json.loads(fixture.read_text()) if v["outcome"] == "project"]
if len(sys.argv) > 1:
    model = ifcopenshell.open(sys.argv[1])
else:
    model = ifcopenshell.file(schema="IFC4")
    project = model.create_entity("IfcProject", GlobalId=ifcopenshell.guid.new(), Name="Project")
    library = model.create_entity("IfcProjectLibrary", GlobalId=ifcopenshell.guid.new(), Name="Catalogue")
    model.create_entity("IfcRelDeclares", GlobalId=ifcopenshell.guid.new(), RelatingContext=project, RelatedDefinitions=[library])
    for row in rows:
        info = model.create_entity("IfcDocumentInformation", Identification=row["id"], Name=row["id"], ElectronicFormat=row["mediaType"])
        reference = model.create_entity("IfcDocumentReference", Location=row["uri"], Identification=row["id"], ReferencedDocument=info)
        model.create_entity("IfcRelAssociatesDocument", GlobalId=ifcopenshell.guid.new(), RelatedObjects=[library], RelatingDocument=reference)
assert model.schema == "IFC4"
logger = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model, logger, express_rules=True)
assert not logger.statements, logger.statements
actual = {}
for relation in model.by_type("IfcRelAssociatesDocument"):
    assert len(relation.RelatedObjects) == 1 and relation.RelatedObjects[0].is_a("IfcProjectLibrary")
    ref = relation.RelatingDocument
    assert ref.is_a("IfcDocumentReference") and ref.ReferencedDocument is not None
    info = ref.ReferencedDocument
    assert ref.Identification == info.Identification
    actual[ref.Identification] = (ref.Location, info.ElectronicFormat)
expected = {r["id"]:(r["uri"],r["mediaType"]) for r in rows}
assert actual == expected, (actual, expected)
again = ifcopenshell.file.from_string(model.to_string())
assert len(again.by_type("IfcDocumentReference")) == len(rows)
print("IfcOpenShell IFC4 document associations and round-trip passed")
