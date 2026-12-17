import json
from pathlib import Path
import xml.etree.ElementTree as ET
fixture=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🔣️.json")
case=json.loads(fixture.read_text(encoding="utf-8"))[0]
root=ET.fromstring(case["source"])
local=lambda tag: tag.rsplit("}",1)[-1]
assert local(root.tag)=="svg"
assert [local(node.tag) for node in root.iter()]==["svg","g","path","rect"]
assert root.get("width")=="200" and root.get("height")=="100"
print("Independent XML structure oracle passed")
