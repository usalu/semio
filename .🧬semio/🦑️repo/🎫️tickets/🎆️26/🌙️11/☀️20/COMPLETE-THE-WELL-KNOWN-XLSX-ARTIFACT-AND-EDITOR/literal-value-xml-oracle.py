"""🔎 Independently interpret the literal case XML using lxml."""
import math
from pathlib import Path
import struct
import sys
from lxml import etree

namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
cases = Path(sys.argv[1]).read_text().splitlines()
for line in cases:
    kind, state, value, expected, target = line.split("\t")
    cell = etree.Element("{" + namespace + "}c", t=kind)
    if state == "present":
        etree.SubElement(cell, "{" + namespace + "}v").text = value
    parsed = etree.fromstring(etree.tostring(cell))
    children = parsed.xpath("s:v/text()", namespaces={"s": namespace})
    source = "".join(children)
    if parsed.get("t") == "n":
        if source == "":
            result = ("empty", "")
        else:
            try:
                number = float(source)
            except ValueError:
                number = math.nan
            result = ("number", number) if math.isfinite(number) else ("unsupported", "")
    elif parsed.get("t") == "b":
        result = ("boolean", str(source.strip().lower() in ("1", "true")).lower())
    else:
        result = ("unsupported", "")
    assert result[0] == expected, (line, result)
    if expected == "number":
        assert struct.pack(">d", result[1]) == struct.pack(">d", float(target)), (line, result)
    else:
        assert result[1] == target, (line, result)
print(f"lxml oracle passed {len(cases)} literal cases")
