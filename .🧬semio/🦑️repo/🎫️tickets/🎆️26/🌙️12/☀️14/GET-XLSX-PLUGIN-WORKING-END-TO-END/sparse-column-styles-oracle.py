"""🎨 Verify exact inherited style slots by independent XML inspection."""
import json
import sys
from pathlib import Path
from lxml import etree

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
for case in cases:
    namespace = "http://purl.oclc.org/ooxml/spreadsheetml/main" if case["strict"] else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    def qname(name):
        return f"{{{namespace}}}{name}"
    worksheet = etree.Element(qname("worksheet"))
    columns = etree.SubElement(worksheet, qname("cols"))
    for low, high, style in case["definitions"]:
        etree.SubElement(columns, qname("col"), min=str(low), max=str(high), style=str(style))
    document = etree.fromstring(etree.tostring(worksheet))
    result = []
    for column in case["columns"]:
        for node in document.findall(f"{qname('cols')}/{qname('col')}"):
            if int(node.get("min")) <= column + 1 <= int(node.get("max")):
                result.append([column, int(node.get("style"))])
                break
    assert result == case["expected"], case["name"]
print(f"{len(cases)} independent lxml column style cases passed")
