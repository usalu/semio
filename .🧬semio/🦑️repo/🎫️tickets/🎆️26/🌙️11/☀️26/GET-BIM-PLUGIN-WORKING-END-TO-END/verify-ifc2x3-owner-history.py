from pathlib import Path
import json
import ifcopenshell

vectors = json.loads(Path(__file__).with_name("ifc2x3-owner-history.vectors.json").read_text())
for case in vectors:
    author, organization = case["identity"]
    graph = ifcopenshell.file(schema="IFC2X3")
    person = graph.create_entity("IfcPerson", FamilyName=author)
    organization_row = graph.create_entity("IfcOrganization", Name=organization)
    owner = graph.create_entity("IfcPersonAndOrganization", person, organization_row)
    application = graph.create_entity("IfcApplication", organization_row, "1", "semio BIM", "semio.bim")
    graph.create_entity("IfcOwnerHistory", OwningUser=owner, OwningApplication=application, ChangeAction="ADDED", CreationDate=0)
    actual = [line for line in graph.to_string().splitlines() if line.startswith("#")]
    assert actual == case["rows"], (case["name"], actual)
    round_tripped = ifcopenshell.file.from_string(graph.to_string())
    assert round_tripped[5].OwningUser.ThePerson.FamilyName == author
    assert round_tripped[5].OwningApplication.ApplicationDeveloper.Name == organization
    assert round_tripped[5].ChangeAction == "ADDED"
    assert round_tripped[5].CreationDate == 0
    print(case["name"], "all owner-history rows and round-trip bindings matched")
