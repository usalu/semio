"""📐 Verify independent IFC4 row extents for installed Stdio round-trip fixtures."""
from hashlib import sha256
from pathlib import Path
import json
import re

import ifcopenshell

ticket = Path(__file__).parent
repo = Path.cwd()
catalog = next(repo.glob("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/🔣️.json"))
data = json.loads(catalog.read_text())
assert len(data["samples"]) == 3

def fact(path, digest, count, issued=False):
    raw = path.read_bytes()
    assert sha256(raw).hexdigest() == digest
    doc = ifcopenshell.open(str(path))
    assert doc.schema == "IFC4"
    identities = [(entity.id(), entity.is_a()) for entity in doc]
    ids = [row[0] for row in identities]
    assert len(identities) == len(set(ids)) == count and min(ids) > 0
    if issued:
        expected = list(range(1, count + 1))
        declared = [int(value) for value in re.findall(rb"(?m)^#([0-9]+)\s*=", raw)]
        assert declared == expected and sorted(ids) == expected
    rebuilt = ifcopenshell.file.from_string(doc.to_string())
    assert sorted((entity.id(), entity.is_a()) for entity in rebuilt) == sorted(identities)
    assert [len(doc.header.file_description.description),
            len(doc.header.file_name.author),
            len(doc.header.file_schema.schema_identifiers)] == [
                len(rebuilt.header.file_description.description),
                len(rebuilt.header.file_name.author),
                len(rebuilt.header.file_schema.schema_identifiers)]
    return {"path": str(path.relative_to(repo)), "sha256": digest, "rowCount": count,
            "firstId": min(ids), "lastId": max(ids), "orderedIssuedRows": issued}

official = [fact(catalog.parent / item["file"], item["sha256"], item["entityCount"]) for item in data["samples"]]
house = json.loads((ticket / "ground-bay-history.vectors.json").read_text())["captures"]
house_facts = [fact(ticket / item["path"], item["sha256"], 6052, True) for item in house]
print(json.dumps({"official": official, "issuedHouse": house_facts}, ensure_ascii=False, indent=2))
