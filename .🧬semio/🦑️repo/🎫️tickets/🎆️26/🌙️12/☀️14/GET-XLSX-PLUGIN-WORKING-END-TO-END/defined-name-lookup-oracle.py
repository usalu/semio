import json, re, sys
from pathlib import Path
from jsonschema import Draft202012Validator
from lxml import etree

root = Path(sys.argv[1])
vectors = json.loads((root / "defined-name-lookup.json").read_text())
schema = json.loads((root / "defined-name-lookup.schema.json").read_text())
Draft202012Validator(schema).validate(vectors)
for case in vectors["cases"]:
    ns = "http://purl.oclc.org/ooxml/spreadsheetml/main" if case["strict"] else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    xml = f'<workbook xmlns="{ns}" xmlns:x="urn:extension">{case["children"]}</workbook>'
    tree = etree.fromstring(xml.encode())
    folded = case.get("mode") == "ascii-case-insensitive"
    if folded and not case["name"].isascii():
        assert case["status"] == "invalid" and case["expression"] is None
        continue
    groups = tree.findall(f"{{{ns}}}definedNames")
    matches = []
    bad = len(groups) > 1
    for group in groups:
        for node in group.findall(f"{{{ns}}}definedName"):
            name = node.get("name")
            candidate = name.lower() if folded and name is not None else name
            expected_name = case["name"].lower() if folded else case["name"]
            if candidate != expected_name:
                continue
            raw = node.get("localSheetId")
            if raw is not None and (not re.fullmatch(r"[+]?[0-9]+", raw) or int(raw) > 4294967295):
                bad = True
                continue
            if (None if raw is None else int(raw)) == case["sheet"]:
                matches.append("".join(node.itertext()))
    status = "invalid" if bad or len(matches) > 1 else "found" if matches else "missing"
    assert (status, matches[0] if status == "found" else None) == (case["status"], case["expression"]), case["id"]
print(f"{len(vectors['cases'])} scoped defined-name lookups passed")
