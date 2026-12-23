"""🔮️ IfcOpenShell reads the group fixture, checks it against the schema rules and finds the element groups the shared table expects."""
import json
import os
import sys

import ifcopenshell
import ifcopenshell.validate
import ifcopenshell.util.element

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "..", "🧫️fixtures", "🏗️ifc", "👪️groups")


def members(group):
    """👪️ The elements a group holds, those of nested groups included."""
    held = group.IsGroupedBy
    for relation in held if isinstance(held, (tuple, list)) else [held] if held else []:
        for part in relation.RelatedObjects:
            yield from members(part) if part.is_a("IfcGroup") else [part]


def element_groups(model):
    """🧮️ The outermost groups that are element groups, by name, each with its member names."""
    groups = model.by_type("IfcGroup", include_subtypes=False)
    held = {part.id() for relation in model.by_type("IfcRelAssignsToGroup") for part in relation.RelatedObjects}
    found = [{"name": group.Name, "id": ifcopenshell.util.element.get_pset(group, "Semio_Authoring", "Id"), "members": sorted(part.Name for part in members(group))} for group in groups if group.id() not in held and group.ObjectType in (None, "SemioGroup")]
    return sorted(found, key=lambda group: group["name"])


def main(path=os.path.join(FIXTURE, "👪️groups.ifc")):
    """🧾️ Exits with one when the file breaks the schema or holds other groups than the table."""
    model = ifcopenshell.open(path)
    logger = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, logger)
    with open(os.path.join(FIXTURE, "🔣️.json"), encoding="utf-8") as stream:
        expected = json.load(stream)["groups"]
    found = element_groups(model)
    print(json.dumps({"problems": [str(problem.get("message")) for problem in logger.statements], "found": found}, ensure_ascii=False))
    return 0 if not logger.statements and found == expected else 1


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
