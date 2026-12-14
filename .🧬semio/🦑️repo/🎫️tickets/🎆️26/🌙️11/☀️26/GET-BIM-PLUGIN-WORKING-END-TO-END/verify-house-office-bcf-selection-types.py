"""🔗 Verify authored BCF selection tags and IFC GUIDs using retained captures."""
import json
import hashlib
from pathlib import Path
import sys
import ifcopenshell

ticket = Path(__file__).parent
assets = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets")
house = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"][0]
office = {
    "path": "🗑️generated/acceptance-1796801740893-f9e2d047/Office-Building.ifc",
    "sha256": "609072a42d56577d8961b4866094908695eba4147cfa88dba790e99121c38650",
}
families = set()
selected_types = set()
for asset, capture in [("🏡️house", house), ("🏢️office", office)]:
    path = ticket / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    source = json.loads((assets / asset / "📸️snapshot.json").read_text())
    model = ifcopenshell.open(str(path))
    assert model.schema == "IFC4"
    tagged = {}
    for element in model.by_type("IfcElement"):
        tag = element.Tag
        if tag:
            assert element.attribute_name(7) == "Tag"
            tagged.setdefault(tag, []).append(element)
            families.add(element.is_a().upper())
    for issue in source["issues"].values():
        for id in set(issue["elements"]) | set(issue.get("viewpoint", {}).get("isolate", [])):
            selected, = tagged[id]
            assert model.by_guid(selected.GlobalId).id() == selected.id()
            assert len(ifcopenshell.guid.expand(selected.GlobalId)) == 32
            selected_types.add(selected.is_a().upper())
            print(asset, id, selected.is_a(), selected.GlobalId)
if len(sys.argv) > 1:
    source = Path(sys.argv[1]).read_text()
    start = source.index("fn tagged_bcf_occurrence(")
    available = source[start:source.index("impl OriginalBcfProductLookup", start)]
    assert all(f'"{name}"' in available for name in families)
print("Tagged IFC4 element families:", ", ".join(sorted(families)))
