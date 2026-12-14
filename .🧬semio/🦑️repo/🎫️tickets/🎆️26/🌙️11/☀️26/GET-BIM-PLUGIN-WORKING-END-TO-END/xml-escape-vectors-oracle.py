from pathlib import Path
import unicodedata
import xml.etree.ElementTree as ET

root = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/zbd-xml-escape/tree")
fixture = next(root.rglob("*cases.tsv"))
count = 0
for line in fixture.read_text().splitlines():
    mode, filtering, raw_hex, encoded_hex = line.split("|")
    raw = bytes.fromhex(raw_hex).decode()
    expected = "".join(c for c in raw if filtering != "filtered" or unicodedata.category(c) != "Cc" or c in "\t\n\r")
    encoded = bytes.fromhex(encoded_hex).decode()
    xml = f'<root value="{encoded}"/>' if mode == "attribute" else f"<root>{encoded}</root>"
    root_node = ET.fromstring(xml)
    actual = root_node.attrib["value"] if mode == "attribute" else (root_node.text or "")
    assert actual == expected
    count += 1
print(f"{count} XML escape vectors validated by ElementTree")
