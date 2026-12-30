import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET


folder = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
for suffix, field in [("x82", "LblPrj"), ("onlv", "lvbezeichnung")]:
    template = (folder / f"0.{suffix}").read_text(encoding="utf-8")
    for i, transport in enumerate(fixture["encodings"]):
        target = template.replace('encoding="UTF-8"', f'encoding="{transport["encoding"]}"')
        codec = {"utf16le": "utf-16le", "utf16be": "utf-16be"}.get(transport["codec"], transport["codec"])
        independent = bytes(transport["bom"]) + target.encode(codec, errors="strict")
        assert independent == (folder / f"{i}.{suffix}").read_bytes()
        projected = ET.fromstring(independent[len(transport["bom"]):].decode(codec))
        assert next(element.text for element in projected.iter() if element.tag.endswith("}" + field)) == fixture["text"]
        (folder / f"python-{i}.{suffix}").write_bytes(independent)
