"""🔑 Verify the portable Info-key rename cases with pypdf's dictionary model."""
import json
from pathlib import Path
from pypdf.generic import DictionaryObject, NameObject, TextStringObject

fixture = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🧫️rename.json")
data = json.loads(fixture.read_text())
reserved = {"Title", "Author", "Subject", "Keywords", "Creator", "Producer", "CreationDate", "ModDate", "Trapped"}
for case in data["cases"]:
    raw = case.get("entries", data["entries"])
    entries = DictionaryObject({NameObject("/" + entry["key"]): TextStringObject(entry["value"]) for entry in raw})
    token = case["path"].removeprefix("/info/extra/")
    invalid = any(token[index:index + 2] not in ("~0", "~1") for index, character in enumerate(token) if character == "~")
    old = "/" + token.replace("~1", "/").replace("~0", "~")
    new = "/" + case["key"]
    if invalid:
        result = "invalid"
    elif old not in entries:
        result = "missing"
    elif sum(entry["key"] == old[1:] for entry in raw) != 1:
        result = "ambiguous"
    elif new == old:
        result = "unchanged"
    elif new in entries or case["key"] in reserved:
        result = "collision"
    else:
        pairs = [(NameObject(new) if key == old else key, value) for key, value in entries.items()]
        entries = DictionaryObject(dict(pairs))
        result = "changed"
    assert result == case["result"], (case, result)
    if "keys" in case:
        assert [key[1:] for key in entries] == case["keys"], (case, entries)
        assert list(entries.values()) == [entry["value"] for entry in raw]
print(f"{len(data['cases'])} reference cases passed")
