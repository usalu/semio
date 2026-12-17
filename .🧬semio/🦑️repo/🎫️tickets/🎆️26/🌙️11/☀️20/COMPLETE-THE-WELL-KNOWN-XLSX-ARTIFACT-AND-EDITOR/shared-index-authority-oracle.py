from pathlib import Path
import sys

for path in Path(".venv/lib").glob("python*/site-packages"):
    sys.path.insert(0, str(path))
from lxml import etree

ticket = Path(__file__).resolve().parent
lines = (ticket / "🗑️generated/store-shared-index-authority/witness.txt").read_text().splitlines()
counts = {label: int(count) for line in lines if line.startswith("CATALOG\t") for _, label, count in [line.split("\t")]}
namespaces = {"TRANSITIONAL": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "STRICT": "http://purl.oclc.org/ooxml/spreadsheetml/main"}
assert counts.keys() == namespaces.keys()
for label, namespace in namespaces.items():
    foreign = next(value for value in namespaces.values() if value != namespace)
    xml = f'<w:sst xmlns:w="{namespace}" xmlns:o="{foreign}"> <w:si/><o:si/><w:si xmlns:w="urn:shadow"/><w:si><w:t>retained</w:t></w:si></w:sst>'
    root = etree.fromstring(xml.encode())
    assert len(root.findall(f"{{{namespace}}}si")) == counts[label] == 2
print("PASS lxml confirms both source-bound catalog counts")
