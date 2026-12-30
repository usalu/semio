"""🔎 Independently inspect OPC namespace, worksheet order and numeric edit."""
import posixpath
import sys
import zipfile
import xml.etree.ElementTree as ET

path, dialect, value = sys.argv[1:]
main = "http://purl.oclc.org/ooxml/spreadsheetml/main" if dialect == "strict" else "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rel = "http://purl.oclc.org/ooxml/officeDocument/relationships" if dialect == "strict" else "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
pkg = "http://schemas.openxmlformats.org/package/2006/relationships"
expected = ["Märkte", "Länder"] if dialect == "strict" else ["Data", "Notes"]
with zipfile.ZipFile(path) as archive:
    assert archive.testzip() is None
    book = ET.fromstring(archive.read("xl/workbook.xml"))
    assert book.tag == f"{{{main}}}workbook"
    if dialect == "strict":
        assert book.get("conformance") == "strict"
    sheets = book.find(f"{{{main}}}sheets")
    assert sheets is not None
    assert [sheet.get("name") for sheet in sheets] == expected
    links = ET.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    rid = sheets[0].get(f"{{{rel}}}id")
    matches = [link for link in links if link.tag == f"{{{pkg}}}Relationship" and link.get("Id") == rid and link.get("Type") == f"{rel}/worksheet"]
    assert len(matches) == 1
    target = matches[0].get("Target")
    assert target and not target.startswith("/")
    sheet_path = posixpath.normpath(posixpath.join("xl", target))
    assert sheet_path.startswith("xl/")
    sheet = ET.fromstring(archive.read(sheet_path))
    assert sheet.tag == f"{{{main}}}worksheet"
    cell = sheet.find(f".//{{{main}}}c[@r='B2']")
    assert cell is not None and cell.get("t", "n") == "n"
    assert float(cell.findtext(f"{{{main}}}v")) == float(value)
if dialect != "strict":
    from openpyxl import load_workbook
    book = load_workbook(path, data_only=True)
    assert book.sheetnames == expected
    assert book[expected[0]]["B2"].value == float(value)
    book.close()
print(f"{dialect}: OPC namespace, sheet order and B2 verified")
