"""🔬️ Reads the IFC the gaps-files scenario exported with the installed IfcOpenShell: the element group with its members and the note and dimension drawn in a section view."""
import sys

import ifcopenshell


def findings(model):
    """⚖️ One line for every part of the expectation the file lacks."""
    wrong = []
    groups = [group for group in model.by_type("IfcGroup") if group.ObjectType == "SemioGroup"]
    members = [sorted(item.is_a() for relation in group.IsGroupedBy for item in relation.RelatedObjects) for group in groups]
    if members != [["IfcWall", "IfcWall"]] and members != [["IfcWallStandardCase", "IfcWallStandardCase"]]:
        wrong.append(f"expected one SemioGroup of two walls, found {members}")
    in_building = {item.id() for relation in model.by_type("IfcRelContainedInSpatialStructure") if relation.RelatingStructure.is_a("IfcBuilding") for item in relation.RelatedElements}
    annotations = model.by_type("IfcAnnotation")
    for kind in ("TextNote", "Dimension"):
        found = [annotation for annotation in annotations if annotation.ObjectType == kind]
        if len(found) != 1:
            wrong.append(f"expected one {kind} annotation, found {len(found)}")
            continue
        if found[0].id() not in in_building:
            wrong.append(f"the {kind} of the section is not contained in the building")
        if not found[0].Description or found[0].Representation is None:
            wrong.append(f"the {kind} has no printed text or no drawing")
    return wrong


def main(path):
    """🧾️ Prints the findings and fails when there are any."""
    wrong = findings(ifcopenshell.open(path))
    print("\n".join(wrong) if wrong else "IFC holds the group and the view annotations")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
