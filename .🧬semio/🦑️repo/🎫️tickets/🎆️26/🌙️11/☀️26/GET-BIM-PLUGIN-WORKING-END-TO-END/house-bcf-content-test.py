import runpy
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reference = generated / "acceptance-1796802184244-64b136ad" / "Family-House.bcfzip"
inspect = runpy.run_path(str(ticket / "bim-house-exports-oracle.py"))["inspect_bcf"]
output = generated / "house-content-preview"
with zipfile.ZipFile(reference) as archive:
    retained = {name: archive.read(name) for name in archive.namelist()}

markup = next(name for name in retained if name.endswith("/markup.bcf"))
view = next(name for name in retained if name.endswith(".bcfv"))

def amended(name, mutate):
    xml = ET.fromstring(retained[name])
    mutate(xml)
    return ET.tostring(xml, encoding="utf-8")

def drop_first(parent, tag):
    parent.remove(parent.find(tag))

cases = (
    ("missing-viewpoint", {view: None}, "viewpoint package entry"),
    ("lost-comment", {markup: amended(markup, lambda xml: drop_first(xml, "Comment"))}, "authored comments"),
    ("lost-component", {view: amended(view, lambda xml: drop_first(xml.find("Components/Selection"), "Component"))}, "selected IFC components"),
    ("wrong-camera", {view: amended(view, lambda xml: setattr(xml.find("PerspectiveCamera/FieldOfView"), "text", "80"))}, "camera field of view"),
    ("lost-clipping-plane", {view: amended(view, lambda xml: drop_first(xml.find("ClippingPlanes"), "ClippingPlane"))}, "clipping planes"),
    ("wrong-viewpoint-guid", {view: amended(view, lambda xml: xml.set("Guid", "wrong"))}, "viewpoint identity"),
)
assert inspect(reference) == ["Check the headroom above the main stair"]
for name, changes, message in cases:
    control = output / f"{name}.bcfzip"
    with zipfile.ZipFile(control, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for member, value in (retained | changes).items():
            if value is not None:
                archive.writestr(member, value)
    try:
        inspect(control)
    except ValueError as error:
        assert message in str(error), (name, str(error))
    else:
        raise AssertionError(f"BCF gate accepted {name}")
print(f"Retained House BCF passed; {len(cases)} malformed semantic controls were rejected.")


import ifcopenshell

ifc = generated / "acceptance-1796803866284-2d4b3063" / "Family-House.ifc"
try:
    inspect(reference, ifc_path=ifc)
except ValueError as error:
    assert "absent from the paired IFC" in str(error), error
else:
    raise AssertionError("Historical BCF unexpectedly resolves in its paired IFC")

model = ifcopenshell.open(str(ifc))
main_stair, = [item.GlobalId for item in model.by_type("IfcStair") if item.Name == "Main Stair"]
south_wall, = [item.GlobalId for item in model.by_type("IfcWall") if item.Name == "Basement South"]
wrong_stair = next(item.GlobalId for item in model.by_type("IfcStairFlight") if item.Name == "Main Stair")

def linked_control(name, stair):
    def link(xml):
        selected = xml.findall("Components/Selection/Component")
        remap = dict(zip((item.get("IfcGuid") for item in selected), (stair, south_wall), strict=True))
        for item in xml.findall(".//Component"):
            item.set("IfcGuid", remap[item.get("IfcGuid")])
    result = output / f"{name}.bcfzip"
    with zipfile.ZipFile(result, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for member, value in (retained | {view: amended(view, link)}).items():
            archive.writestr(member, value)
    return result

assert inspect(linked_control("paired-link-control", main_stair), ifc_path=ifc) == inspect(reference)
try:
    inspect(linked_control("paired-flight-control", wrong_stair), ifc_path=ifc)
except ValueError as error:
    assert "IfcStair named Main Stair" in str(error), error
else:
    raise AssertionError("BCF paired check accepted a stair flight in place of its parent")
print("Historical linked IFC regression reproduced; linked positive passed; stair-flight substitution rejected.")
