"""📗 Handcraft a small workbook with known cells for official schema and browser replay."""

import argparse
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


PACKAGE = "http://schemas.openxmlformats.org/package/2006"
MIME = "application/vnd.openxmlformats-officedocument.spreadsheetml"

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--profile", choices=["strict", "transitional"], default="strict")
parser.add_argument("--shared-strings", action="store_true")
parser.add_argument("output", type=Path)
options = parser.parse_args()
if options.profile == "strict":
    OFFICE = "http://purl.oclc.org/ooxml/officeDocument/relationships"
    SHEET = "http://purl.oclc.org/ooxml/spreadsheetml/main"
else:
    OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    SHEET = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"

files = {
    "[Content_Types].xml": f"""<Types xmlns="{PACKAGE}/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="{MIME}.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="{MIME}.worksheet+xml"/>
  <Override PartName="/xl/worksheets/sheet2.xml" ContentType="{MIME}.worksheet+xml"/>
</Types>""",
    "_rels/.rels": f"""<Relationships xmlns="{PACKAGE}/relationships">
  <Relationship Id="rId1" Type="{OFFICE}/officeDocument" Target="xl/workbook.xml"/>
</Relationships>""",
    "xl/workbook.xml": f"""<workbook xmlns="{SHEET}" xmlns:r="{OFFICE}" conformance="{options.profile}">
  <sheets>
    <sheet name="Eingaben" sheetId="1" r:id="rId1"/>
    <sheet name="Kontrolle" sheetId="2" r:id="rId2"/>
  </sheets>
</workbook>""",
    "xl/_rels/workbook.xml.rels": f"""<Relationships xmlns="{PACKAGE}/relationships">
  <Relationship Id="rId1" Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/>
  <Relationship Id="rId2" Type="{OFFICE}/worksheet" Target="worksheets/sheet2.xml"/>
</Relationships>""",
    "xl/worksheets/sheet1.xml": f"""<worksheet xmlns="{SHEET}">
  <sheetData>
    <row r="1">
      <c r="A1" t="inlineStr"><is><t>ID</t></is></c>
      <c r="B1" t="inlineStr"><is><t>  Behalten  </t></is></c>
      <c r="C1"><v>5</v></c>
      <c r="D1"><f>C1+1</f><v>6</v></c>
    </row>
  </sheetData>
</worksheet>""",
    "xl/worksheets/sheet2.xml": f"""<worksheet xmlns="{SHEET}">
  <sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Unverändert</t></is></c></row></sheetData>
</worksheet>""",
}

if options.shared_strings:
    files["[Content_Types].xml"] = files["[Content_Types].xml"].replace("</Types>", f'  <Override PartName="/xl/sharedStrings.xml" ContentType="{MIME}.sharedStrings+xml"/>\n</Types>')
    relationship = f'  <Relationship Id="rId3" Type="{OFFICE}/sharedStrings" Target="sharedStrings.xml"/>'
    files["xl/_rels/workbook.xml.rels"] = files["xl/_rels/workbook.xml.rels"].replace("</Relationships>", f"{relationship}\n</Relationships>")
    files["xl/worksheets/sheet1.xml"] = files["xl/worksheets/sheet1.xml"].replace("</row>", '  <c r="E1" t="s"><v>0</v></c>\n    </row>')
    files["xl/sharedStrings.xml"] = f'<sst xmlns="{SHEET}"><si><t>  Pool  </t></si></sst>'

with ZipFile(options.output, "x") as archive:
    for path, content in files.items():
        archive.writestr(ZipInfo(path), '<?xml version="1.0" encoding="UTF-8"?>\n' + content, compress_type=ZIP_DEFLATED)
