import ifcopenshell
import ifcopenshell.guid

model = ifcopenshell.file(schema="IFC4")
systems = {
    key: model.create_entity("IfcClassification", Name=key)
    for key in ("first", "second")
}
holders = [model.create_entity("IfcWall", GlobalId=ifcopenshell.guid.new()) for _ in range(5)]
assignments = [
    (holders[0], "first", "å-42"),
    (holders[1], "first", "å-42"),
    (holders[2], "second", "å-42"),
    (holders[3], "first", ""),
    (holders[4], "absent", "x"),
]
references = {}
groups = {}
for holder, system, code in assignments:
    if system not in systems:
        continue
    key = system, code
    if key not in references:
        references[key] = model.create_entity("IfcClassificationReference", None, code or None, None, systems[system], None, None)
    reference = references[key]
    groups.setdefault(reference, []).append(holder)
for reference, related in groups.items():
    model.create_entity("IfcRelAssociatesClassification", GlobalId=ifcopenshell.guid.new(), RelatedObjects=related, RelatingClassification=reference)
assert len(references) == 3
assert len(groups[references["first", "å-42"]]) == 2
assert references["first", "å-42"] != references["second", "å-42"]
assert references["first", ""].Identification is None
for reference in references.values():
    assert len(reference) == 6 and reference.Location is None and reference.Name is None
    assert reference.Description is None and reference.Sort is None
print("IFC4 fallback oracle: 3 references, 3 associations, duplicate reused, systems separated, empty code unset")
