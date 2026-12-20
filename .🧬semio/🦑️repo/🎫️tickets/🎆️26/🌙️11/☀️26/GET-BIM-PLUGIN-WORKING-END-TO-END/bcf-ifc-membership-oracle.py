import json
import sys
import zipfile
import xml.etree.ElementTree as ET
from collections import Counter
from pathlib import Path

import ifcopenshell


def check(ifc_path, bcf_path, vectors_path=None):
    model = ifcopenshell.open(str(ifc_path))
    expected = json.loads(Path(vectors_path).read_text())["cases"] if vectors_path else []
    roots = Counter(root.GlobalId for root in model.by_type("IfcRoot") if root.GlobalId)
    selected = []
    with zipfile.ZipFile(bcf_path) as archive:
        for name in archive.namelist():
            if name.endswith(".bcfv"):
                root = ET.fromstring(archive.read(name))
                for section in root.iter():
                    if section.tag.rsplit("}", 1)[-1] in ("Selection", "Exceptions"):
                        selected.extend(n.attrib["IfcGuid"] for n in section.iter() if "IfcGuid" in n.attrib)
    assert selected, "BCF has no selected or isolated components"
    for guid in selected:
        assert roots[guid] == 1, f"BCF GUID {guid} occurs {roots[guid]} times in IFC"
    for case in expected:
        guid = case["guid"]
        assert guid in selected, f"{case['id']} absent from BCF"
        assert roots[guid] == 1, f"{case['id']} is missing or ambiguous in IFC"
        assert model.by_guid(guid).is_a(case["type"]), f"{case['id']} has wrong IFC product type"
    return len(selected)


if __name__ == "__main__":
    print(f"verified {check(*sys.argv[1:])} BCF references against IFC roots")
