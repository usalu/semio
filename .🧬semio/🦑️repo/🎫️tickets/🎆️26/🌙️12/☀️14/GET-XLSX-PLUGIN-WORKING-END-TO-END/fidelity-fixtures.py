"""Writes the xlsx fidelity fixtures and checks with openpyxl that every input and expected package is a readable workbook."""
import io
import json
import pathlib
import sys
import zipfile

import openpyxl

SML = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PKG = "http://schemas.openxmlformats.org/package/2006/relationships"
TYPES = "http://schemas.openxmlformats.org/package/2006/content-types"
SHEET_ML = "application/vnd.openxmlformats-officedocument.spreadsheetml."
DECLARATION = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
BOM = "\ufeff"


def relationships(*rows):
    return f'<Relationships xmlns="{PKG}">' + "".join(f'<Relationship Id="{i}" Type="{t}" Target="{target}"/>' for i, t, target in rows) + "</Relationships>"


def content_types(*overrides, defaults=()):
    rows = [("rels", "application/vnd.openxmlformats-package.relationships+xml"), ("xml", "application/xml"), *defaults]
    return f'<Types xmlns="{TYPES}">' + "".join(f'<Default Extension="{e}" ContentType="{t}"/>' for e, t in rows) + "".join(f'<Override PartName="/{p}" ContentType="{t}"/>' for p, t in overrides) + "</Types>"


def workbook(extra="", name="Data"):
    return f'<workbook xmlns="{SML}" xmlns:r="{REL}"><sheets><sheet name="{name}" sheetId="1" r:id="rId1"/></sheets>{extra}</workbook>'


def worksheet(cells, extra=""):
    return f'<worksheet xmlns="{SML}" xmlns:r="{REL}"><sheetData><row r="1">{cells}</row></sheetData>{extra}</worksheet>'


def part(path, text):
    return {"path": path, "text": text}


BASE_OVERRIDES = [("xl/workbook.xml", SHEET_ML + "sheet.main+xml"), ("xl/worksheets/sheet1.xml", SHEET_ML + "worksheet+xml")]
STRINGS = ("xl/sharedStrings.xml", SHEET_ML + "sharedStrings+xml")
CHAIN = ("xl/calcChain.xml", SHEET_ML + "calcChain+xml")
ROOT = part("_rels/.rels", relationships(("rId1", REL + "/officeDocument", "xl/workbook.xml")))
SHEET_REL = ("rId1", REL + "/worksheet", "worksheets/sheet1.xml")
STRING_REL = ("rId2", REL + "/sharedStrings", "sharedStrings.xml")
CHAIN_REL = ("rId3", REL + "/calcChain", "calcChain.xml")


def preservation():
    cells = '<c r="A1"><v>1</v></c><c r="B1"><f>A1*2</f><v>2</v></c><c r="C1" t="s"><v>0</v></c>'
    extensions = '<extLst><ext uri="{78C0D931-6437-407d-A8EE-F0AAD7539E65}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:conditionalFormattings/></ext></extLst>'
    custom = '<Größe xmlns="urn:fidelity" länge="1\t2">a\r\nb<![CDATA[c\r\nd]]></Größe>'
    parts = [
        part("[Content_Types].xml", content_types(*BASE_OVERRIDES, STRINGS, CHAIN, defaults=[("bin", "application/vnd.openxmlformats-officedocument.spreadsheetml.printerSettings")])),
        ROOT,
        part("xl/_rels/workbook.xml.rels", relationships(SHEET_REL, STRING_REL, CHAIN_REL)),
        part("xl/workbook.xml", BOM + DECLARATION + workbook()),
        part("xl/worksheets/sheet1.xml", BOM + DECLARATION + worksheet(cells, extensions)),
        part("xl/sharedStrings.xml", f'<sst xmlns="{SML}"><si><t>line one\r\nline two</t></si></sst>'),
        part("xl/calcChain.xml", f'<calcChain xmlns="{SML}"><c r="C1" i="1"/><c r="B1" l="1"/></calcChain>'),
        part("customXml/item1.xml", custom),
    ]
    expected = {
        "xl/workbook.xml": DECLARATION + workbook(),
        "xl/worksheets/sheet1.xml": DECLARATION + worksheet(cells, extensions),
        "xl/sharedStrings.xml": f'<sst xmlns="{SML}"><si><t>line one\nline two</t></si></sst>',
        "xl/calcChain.xml": f'<calcChain xmlns="{SML}"><c r="B1" l="1" i="1"/></calcChain>',
        "customXml/item1.xml": '<Größe xmlns="urn:fidelity" länge="1 2">a\nb<![CDATA[c\nd]]></Größe>',
    }
    return {"parts": parts, "binaryParts": [{"path": "xl/printerSettings/printerSettings1.bin", "bytes": [0, 13, 10, 255, 1]}], "folders": ["xl/", "xl/worksheets/"], "expected": expected, "absent": []}


def stale_chain():
    parts = [
        part("[Content_Types].xml", content_types(*BASE_OVERRIDES, CHAIN)),
        ROOT,
        part("xl/_rels/workbook.xml.rels", relationships(SHEET_REL, CHAIN_REL)),
        part("xl/workbook.xml", workbook()),
        part("xl/worksheets/sheet1.xml", worksheet('<c r="A1"><v>1</v></c>')),
        part("xl/calcChain.xml", f'<calcChain xmlns="{SML}"><c r="B1" i="1"/></calcChain>'),
    ]
    expected = {
        "[Content_Types].xml": content_types(*BASE_OVERRIDES),
        "xl/_rels/workbook.xml.rels": relationships(SHEET_REL),
    }
    return {"parts": parts, "binaryParts": [], "folders": [], "expected": expected, "absent": ["xl/calcChain.xml"]}


def rename():
    def book(sheet, reference):
        return workbook(f'<definedNames><definedName name="Total">{reference}!$A$1</definedName></definedNames>', sheet)

    def sheet(reference):
        return worksheet('<c r="A1"><v>1</v></c>', f'<conditionalFormatting sqref="A1"><cfRule type="expression" priority="1"><formula>{reference}!$A$1&gt;0</formula></cfRule></conditionalFormatting><hyperlinks><hyperlink ref="A1" location="{reference}!A1"/></hyperlinks>')

    def chart(reference):
        return f'<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea><c:barChart><c:ser><c:val><c:numRef><c:f>{reference}!$A$1</c:f></c:numRef></c:val></c:ser></c:barChart></c:plotArea></c:chart></c:chartSpace>'

    parts = [
        part("[Content_Types].xml", content_types(*BASE_OVERRIDES, ("xl/charts/chart1.xml", "application/vnd.openxmlformats-officedocument.drawingml.chart+xml"))),
        ROOT,
        part("xl/_rels/workbook.xml.rels", relationships(SHEET_REL)),
        part("xl/workbook.xml", book("Data", "Data")),
        part("xl/worksheets/sheet1.xml", sheet("Data")),
        part("xl/charts/chart1.xml", chart("Data")),
    ]
    expected = {
        "xl/workbook.xml": book("New Data", "'New Data'"),
        "xl/worksheets/sheet1.xml": sheet("'New Data'"),
        "xl/charts/chart1.xml": chart("'New Data'"),
    }
    return {"parts": parts, "binaryParts": [], "folders": [], "from": "Data", "to": "New Data", "expected": expected, "absent": []}


def padded_text():
    parts = [
        part("[Content_Types].xml", content_types(*BASE_OVERRIDES)),
        ROOT,
        part("xl/_rels/workbook.xml.rels", relationships(SHEET_REL)),
        part("xl/workbook.xml", workbook()),
        part("xl/worksheets/sheet1.xml", worksheet('<c r="A1" t="inlineStr"><is><t>x</t></is></c>')),
    ]
    expected = {"xl/worksheets/sheet1.xml": worksheet('<c r="A1" t="inlineStr"><is><t xml:space="preserve">  padded  </t></is></c>')}
    return {"parts": parts, "binaryParts": [], "folders": [], "value": "  padded  ", "expected": expected, "absent": []}


def package(case, overlay):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        for folder in case["folders"] if not overlay else []:
            archive.writestr(folder, b"")
        for row in case["parts"]:
            if not (overlay and row["path"] in case["absent"]):
                archive.writestr(row["path"], overlay.get(row["path"], row["text"]))
        for row in case["binaryParts"]:
            archive.writestr(row["path"], bytes(row["bytes"]))
    buffer.seek(0)
    return buffer


def main(target):
    cases = {"preservation": preservation(), "staleChain": stale_chain(), "rename": rename(), "paddedText": padded_text()}
    for name, case in cases.items():
        openpyxl.load_workbook(package(case, {}))
        saved = openpyxl.load_workbook(package(case, case["expected"]))
        print(name, saved.sheetnames, [cell.value for cell in saved.worksheets[0][1]], openpyxl.__version__)
    cases["hostile"] = {"nestingDepth": 600, "declaredBytes": 1073741824, "nestingMessage": "nesting exceeds", "expansionMessage": "expands past"}
    fixture = {"schema": "semio.xlsx.fidelity/v1", **cases}
    target = pathlib.Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(fixture, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


main(sys.argv[1])
