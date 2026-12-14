"""🧷 Verify the complete issued House wall roster and the captured BCF identity mismatch."""
from hashlib import sha256
from pathlib import Path
import json
from xml.etree import ElementTree
from zipfile import ZipFile

import ifcopenshell

ticket = Path(__file__).parent
capture_index = json.loads((ticket / "ground-bay-history.vectors.json").read_text())
source = Path(json.loads((ticket / "remaining-ceiling-vectors.json").read_text())["source"])
assert sha256(source.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
model = json.loads(source.read_text())
issue = model["issues"]["is-1"]
assert issue["elements"] == issue["viewpoint"]["isolate"] == ["sr-main", "w-b-south"]

def ordered_walls(doc):
    walls = sorted(doc.by_type("IfcWall"), key=lambda row: row.id())
    assert len(walls) == len(model["walls"]) == 30
    assert [row.Tag for row in walls] == sorted(model["walls"])
    assert len({row.GlobalId for row in walls}) == len(walls)
    for row in walls:
        assert len(row.GlobalId) == 22 and doc.by_guid(row.GlobalId).Tag == row.Tag
        assert ifcopenshell.guid.compress(ifcopenshell.guid.expand(row.GlobalId)) == row.GlobalId
    return [[row.Tag, row.GlobalId, row.id()] for row in walls]

def issued_issue_ids(doc):
    products = [*doc.by_type("IfcWall"), *doc.by_type("IfcStair")]
    by_name = {row.Tag: row for row in products}
    entries = [[key, by_name[key].GlobalId, by_name[key].id()] for key in issue["elements"]]
    for key, guid, row_id in entries:
        assert doc.by_guid(guid).Tag == key and doc.by_guid(guid).id() == row_id
    return entries

data = []
for artifact in capture_index["captures"]:
    path = ticket / artifact["path"]
    assert sha256(path.read_bytes()).hexdigest() == artifact["sha256"]
    doc = ifcopenshell.open(str(path))
    data.append((ordered_walls(doc), issued_issue_ids(doc)))
assert data[0] == data[1]
walls, issue_ids = data[0]
assert issue_ids == [["sr-main", "3jPqHTe7Iyf5Ms3g0VRTEU", 2070],
                     ["w-b-south", "1vqatr$Pm4$cS0bcVOnyrR", 659]]

archive = ticket / "🗑️generated/acceptance-1796802184244-64b136ad"
raw_ifc = archive / "previous-Family-House.ifc"
raw_bcf = archive / "Family-House.bcfzip"
assert sha256(raw_ifc.read_bytes()).hexdigest() == capture_index["captures"][0]["sha256"]
assert sha256(raw_bcf.read_bytes()).hexdigest() == "8826674b6aa57ef144a0725107def78f7e09bb4b63ef95d65ea5c07f20ad8c3e"
doc = ifcopenshell.open(str(raw_ifc))
assert ordered_walls(doc) == walls and issued_issue_ids(doc) == issue_ids
with ZipFile(raw_bcf) as bcf:
    names = [name for name in bcf.namelist() if name.endswith(".bcfv")]
    assert len(names) == 1
    view = ElementTree.fromstring(bcf.read(names[0]))
assert view.tag.split("}")[-1] == "VisualizationInfo"
groups = {}
for group in view.iter():
    entries = [node.get("IfcGuid") for node in group if node.tag.split("}")[-1] == "Component"]
    if entries:
        assert all(entries)
        groups[group.tag.split("}")[-1]] = entries
expected_archived = ["00nboKI_QVukttO95fV6Lp", "1KUhIwKxPBVYA6cJgGyQQ7"]
assert groups == {"Selection": expected_archived, "Exceptions": expected_archived}
actual_root_guids = {row.GlobalId for row in doc.by_type("IfcRoot")}
assert set(expected_archived).isdisjoint(actual_root_guids)
print(json.dumps({"walls": walls, "issue": issue_ids, "archivedUnresolved": groups}, indent=2))
