"""The independent side of the Strict journeys: rewrites a Transitional workbook as Strict Open XML and back, so that openpyxl, which reads
Transitional only, can check a Strict file. Usage: python -I xlsx-feature-strict.py to-strict|to-transitional in.xlsx out.xlsx"""

import sys
import zipfile

PAIRS = [
    ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"),
    ("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships"),
    ("http://schemas.openxmlformats.org/drawingml/2006/main", "http://purl.oclc.org/ooxml/drawingml/main"),
    ("http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing", "http://purl.oclc.org/ooxml/drawingml/spreadsheetDrawing"),
    ("http://schemas.openxmlformats.org/officeDocument/2006/extended-properties", "http://purl.oclc.org/ooxml/officeDocument/extendedProperties"),
]

mode, source, target = sys.argv[1:4]
strict = mode == "to-strict"
with zipfile.ZipFile(source) as read, zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as write:
    workbook = read.read("xl/workbook.xml").decode("utf-8")
    if not strict and PAIRS[0][1] not in workbook:
        sys.exit(f"{source} is not a Strict workbook")
    for name in read.namelist():
        data = read.read(name)
        if name.endswith((".xml", ".rels")):
            text = data.decode("utf-8")
            for transitional, purl in PAIRS:
                old, new = (transitional, purl) if strict else (purl, transitional)
                text = text.replace(old, new)
            if name == "xl/workbook.xml":
                text = text.replace("<workbook ", '<workbook conformance="strict" ', 1) if strict else text.replace(' conformance="strict"', "")
            data = text.encode("utf-8")
        write.writestr(name, data)
