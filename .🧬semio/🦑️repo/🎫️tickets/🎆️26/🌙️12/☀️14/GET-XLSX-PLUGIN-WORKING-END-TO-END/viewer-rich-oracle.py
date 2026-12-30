"""📊 Author and independently inspect a cached chart, an uncached fallback and two embedded pictures."""
import copy
import hashlib
import io
import posixpath
import json
import sys
import zipfile
from pathlib import Path
import openpyxl
from base64 import b64decode
from openpyxl.drawing.image import Image as SheetImage
from PIL import Image
from openpyxl.chart.data_source import NumData, NumVal
from openpyxl.worksheet.hyperlink import Hyperlink
from openpyxl.comments import Comment
from lxml import etree

here = Path(__file__).parent
root = here.parents[6]
fixture = json.loads((here / "viewer-rich-fixture.json").read_text())
source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/picture.xlsx"
native_jpeg = json.loads((root / "🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🧪️tests/🧫️fixtures/🔣️.json").read_text())
jpeg = b64decode(next(case["base64"] for case in native_jpeg["cases"] if case["name"] == "color-progressive"))
mode, path = sys.argv[1:]
if mode == "create":
    book = openpyxl.load_workbook(source)
    sheet = book[fixture["sheet"]]
    links = fixture["links"]
    for address, value in links["values"].items(): sheet[address] = value
    sheet["A1"].hyperlink = links["external"]
    sheet["B1"].hyperlink = Hyperlink(ref="B1", location=links["workbook"])
    sheet["C1"].hyperlink = Hyperlink(ref="C1", location=links["hidden"])
    sheet.column_dimensions["C"].hidden = True
    sheet["A1"].comment = Comment(fixture["notes"]["visible"], fixture["notes"]["author"])
    sheet["C1"].comment = Comment(fixture["notes"]["hidden"], fixture["notes"]["author"])
    sheet.add_image(SheetImage(io.BytesIO(jpeg)), fixture["progressivePicture"]["anchor"])
    chart = sheet._charts[0]
    chart.ser[:] = chart.ser[:1]
    chart.ser[0].cat = None
    chart.ser[0].val.numRef.numCache = NumData(ptCount=len(fixture["values"]), pt=[NumVal(idx=index, v=value) for index, value in enumerate(fixture["values"])])
    chart.anchor = fixture["cached"]
    fallback = copy.deepcopy(chart)
    fallback.ser[0].val.numRef.numCache = None
    fallback.anchor = fixture["uncached"]
    unsupported = copy.deepcopy(chart)
    unsupported.grouping = "stacked"
    unsupported.title = fixture["unsupportedChart"]["title"]
    unsupported.anchor = fixture["unsupportedChart"]["anchor"]
    line_book = openpyxl.load_workbook(source.with_name("line-categories.xlsx"))
    marker_chart = copy.deepcopy(line_book.active._charts[0])
    line_book.close()
    marker_chart.ser[:] = marker_chart.ser[:1]
    marker_series = marker_chart.ser[0]
    marker_series.cat = None
    marker_series.val = copy.deepcopy(chart.ser[0].val)
    marker_series.marker.symbol = fixture["markerChart"]["symbol"]
    marker_series.marker.size = fixture["markerChart"]["size"]
    marker_chart.title = fixture["markerChart"]["title"]
    marker_chart.anchor = fixture["markerChart"]["anchor"]
    sheet._charts[:] = [chart, fallback, unsupported, marker_chart]
    book.save(path)
    book.close()
    ns = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments"
    pkg = "http://schemas.openxmlformats.org/package/2006/relationships"
    ctype = "http://schemas.openxmlformats.org/package/2006/content-types"
    relbase = "http://schemas.microsoft.com/office/2017/10/relationships/"
    person_id = "{00000000-0000-0000-0000-000000000001}"
    root_id = "{00000000-0000-0000-0000-000000000002}"
    reply_id = "{00000000-0000-0000-0000-000000000003}"
    hidden_id = "{00000000-0000-0000-0000-000000000004}"
    person = etree.Element("{" + ns + "}personList", nsmap={None: ns})
    etree.SubElement(person, "{" + ns + "}person", id=person_id, displayName=fixture["threads"]["author"])
    thread = etree.Element("{" + ns + "}ThreadedComments", nsmap={None: ns})
    for address, mid, parent, text in [("B1", root_id, None, fixture["threads"]["root"]), ("B1", reply_id, root_id, fixture["threads"]["reply"]), ("C1", hidden_id, None, fixture["threads"]["hidden"])]:
        attrs = {"ref": address, "id": mid, "personId": person_id}
        if parent: attrs["parentId"] = parent
        comment = etree.SubElement(thread, "{" + ns + "}threadedComment", **attrs)
        etree.SubElement(comment, "{" + ns + "}text").text = text
    original = Path(path).read_bytes()
    output = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(original)) as src, zipfile.ZipFile(output, "w") as dst:
        for item in src.infolist():
            data = src.read(item.filename)
            if item.filename in ("xl/_rels/workbook.xml.rels", "xl/worksheets/_rels/sheet1.xml.rels"):
                doc = etree.fromstring(data)
                if item.filename.startswith("xl/_rels/"):
                    etree.SubElement(doc, "{" + pkg + "}Relationship", Id="rIdPeopleSmoke", Type=relbase + "person", Target="persons/person.xml")
                else:
                    etree.SubElement(doc, "{" + pkg + "}Relationship", Id="rIdThreadSmoke", Type=relbase + "threadedComment", Target="../threadedComments/threadedComment1.xml")
                data = etree.tostring(doc)
            if item.filename == "[Content_Types].xml":
                doc = etree.fromstring(data)
                etree.SubElement(doc, "{" + ctype + "}Override", PartName="/xl/persons/person.xml", ContentType="application/vnd.ms-excel.person+xml")
                etree.SubElement(doc, "{" + ctype + "}Override", PartName="/xl/threadedComments/threadedComment1.xml", ContentType="application/vnd.ms-excel.threadedcomments+xml")
                data = etree.tostring(doc)
            dst.writestr(item, data)
        dst.writestr("xl/persons/person.xml", etree.tostring(person))
        dst.writestr("xl/threadedComments/threadedComment1.xml", etree.tostring(thread))
    Path(path).write_bytes(output.getvalue())
elif mode != "check":
    raise ValueError(mode)
book = openpyxl.load_workbook(path)
sheet = book[fixture["sheet"]]
assert len(sheet._images) == 2 and len(sheet._charts) == 4
links = fixture["links"]
assert {address: sheet[address].value for address in links["values"]} == links["values"]
assert sheet["A1"].hyperlink.target == links["external"]
assert sheet["B1"].hyperlink.location == links["workbook"]
assert sheet["C1"].hyperlink.location == links["hidden"] and sheet.column_dimensions["C"].hidden
assert (sheet["A1"].comment.author, sheet["A1"].comment.text) == (fixture["notes"]["author"], fixture["notes"]["visible"])
assert (sheet["C1"].comment.author, sheet["C1"].comment.text) == (fixture["notes"]["author"], fixture["notes"]["hidden"])
image = sheet._images[0]
assert (image.anchor._from.col, image.anchor._from.row) == (0, 7)
assert (image.anchor.ext.cx, image.anchor.ext.cy) == (40 * 9525, 20 * 9525)
assert image.anchor.pic.nvPicPr.cNvPr.descr == fixture["picture"]["name"]
picture_bytes = image._data()
assert picture_bytes.startswith(b"\x89PNG\r\n\x1a\n")
assert hashlib.sha256(picture_bytes).hexdigest() == fixture["picture"]["sha256"]
progressive = fixture["progressivePicture"]
image = sheet._images[1]
assert (image.anchor._from.col, image.anchor._from.row) == (0, 10)
assert (image.anchor.ext.cx, image.anchor.ext.cy) == (progressive["width"] * 9525, progressive["height"] * 9525)
picture_bytes = image._data()
assert picture_bytes == jpeg
assert hashlib.sha256(picture_bytes).hexdigest() == progressive["sha256"]
with Image.open(io.BytesIO(picture_bytes)) as decoded:
    decoded.load()
    assert decoded.format == "JPEG" and decoded.info.get("progressive")
    assert decoded.size == (progressive["width"], progressive["height"])
for chart, coordinate in zip(sheet._charts, [(4, 1), (4, 15)]):
    assert chart.type == "col" and chart.grouping == "clustered" and len(chart.ser) == 1 and chart.ser[0].cat is None
    assert (chart.anchor._from.col, chart.anchor._from.row) == coordinate
points = sheet._charts[0].ser[0].val.numRef.numCache
assert points and points.ptCount == len(fixture["values"])
assert [float(point.v) for point in sorted(points.pt, key=lambda x: x.idx)] == fixture["values"]
assert sheet._charts[1].ser[0].val.numRef.numCache is None
unsupported = sheet._charts[2]
assert unsupported.type == "col" and unsupported.grouping == "stacked" and unsupported.ser[0].val.numRef.numCache is not None
assert (unsupported.anchor._from.col, unsupported.anchor._from.row) == (4, 24)
marker_chart = sheet._charts[3]
assert (marker_chart.anchor._from.col, marker_chart.anchor._from.row) == (4, 33)
assert marker_chart.ser[0].marker.symbol == fixture["markerChart"]["symbol"]
assert marker_chart.ser[0].marker.size == fixture["markerChart"]["size"]
book.close()
with zipfile.ZipFile(path) as archive:
    assert archive.testzip() is None
    names = sorted(name for name in archive.namelist() if name.startswith("xl/charts/chart") and name.endswith(".xml"))
    assert len(names) == 4
    ns = {"c": "http://schemas.openxmlformats.org/drawingml/2006/chart"}
    charts = [etree.fromstring(archive.read(name)) for name in names]
    cached = charts[0].xpath("//c:barChart/c:ser/c:val/c:numRef/c:numCache/c:pt/c:v/text()", namespaces=ns)
    assert [float(value) for value in cached] == fixture["values"]
    assert not charts[1].xpath("//c:barChart/c:ser/c:val/c:numRef/c:numCache", namespaces=ns)
    assert charts[2].xpath("//c:barChart/c:grouping/@val", namespaces=ns) == ["stacked"]
    assert charts[2].xpath("//c:title//a:t/text()", namespaces={**ns,"a":"http://schemas.openxmlformats.org/drawingml/2006/main"}) == [fixture["unsupportedChart"]["title"]]
    values = charts[2].xpath("//c:barChart/c:ser/c:val/c:numRef/c:numCache/c:pt/c:v/text()", namespaces=ns)
    assert [float(value) for value in values] == fixture["values"]
    authored_marker = charts[3].xpath("//c:lineChart/c:ser/c:marker", namespaces=ns)
    assert len(authored_marker) == 1
    assert authored_marker[0].xpath("c:symbol/@val", namespaces=ns) == [fixture["markerChart"]["symbol"]]
    assert authored_marker[0].xpath("c:size/@val", namespaces=ns) == [str(fixture["markerChart"]["size"])]
    line_values = charts[3].xpath("//c:lineChart/c:ser/c:val/c:numRef/c:numCache/c:pt/c:v/text()", namespaces=ns)
    assert [float(value) for value in line_values] == fixture["values"]
    workbook_ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships", "p": "http://schemas.openxmlformats.org/package/2006/relationships"}
    worksheet = etree.fromstring(archive.read("xl/worksheets/sheet1.xml"))
    hyperlink_nodes = worksheet.xpath("s:hyperlinks/s:hyperlink", namespaces=workbook_ns)
    assert [node.get("ref") for node in hyperlink_nodes] == ["A1", "B1", "C1"]
    assert [node.get("location") for node in hyperlink_nodes] == [None, links["workbook"], links["hidden"]]
    rid = hyperlink_nodes[0].get("{" + workbook_ns["r"] + "}id")
    relationships = etree.fromstring(archive.read("xl/worksheets/_rels/sheet1.xml.rels"))
    owned = relationships.xpath("p:Relationship[@Id=$id]", namespaces=workbook_ns, id=rid)
    assert len(owned) == 1 and owned[0].get("Type") == workbook_ns["r"] + "/hyperlink" and owned[0].get("TargetMode") == "External" and owned[0].get("Target") == links["external"]
    comment_rels = relationships.xpath("p:Relationship[@Type=$kind]", namespaces=workbook_ns, kind=workbook_ns["r"] + "/comments")
    assert len(comment_rels) == 1 and comment_rels[0].get("TargetMode") in (None, "Internal")
    target = comment_rels[0].get("Target")
    assert target
    comment_path = posixpath.normpath(target.lstrip("/") if target.startswith("/") else posixpath.join("xl/worksheets", target))
    comments = etree.fromstring(archive.read(comment_path))
    authors = comments.xpath("s:authors/s:author/text()", namespaces=workbook_ns)
    entries = comments.xpath("s:commentList/s:comment", namespaces=workbook_ns)
    assert [(entry.get("ref"), authors[int(entry.get("authorId"))], "".join(entry.xpath("s:text//s:t/text()", namespaces=workbook_ns))) for entry in entries] == [("A1", fixture["notes"]["author"], fixture["notes"]["visible"]), ("C1", fixture["notes"]["author"], fixture["notes"]["hidden"])]
    tns = {"t": "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments", "p": workbook_ns["p"], "ct": "http://schemas.openxmlformats.org/package/2006/content-types"}
    relbase = "http://schemas.microsoft.com/office/2017/10/relationships/"
    thread_rel = relationships.xpath("p:Relationship[@Type=$kind]", namespaces=tns, kind=relbase + "threadedComment")
    workbook_rels = etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    person_rel = workbook_rels.xpath("p:Relationship[@Type=$kind]", namespaces=tns, kind=relbase + "person")
    assert len(thread_rel) == len(person_rel) == 1 and thread_rel[0].get("TargetMode") in (None, "Internal") and person_rel[0].get("TargetMode") in (None, "Internal")
    thread_path = posixpath.normpath(posixpath.join("xl/worksheets", thread_rel[0].get("Target")))
    person_path = posixpath.normpath(posixpath.join("xl", person_rel[0].get("Target")))
    types = etree.fromstring(archive.read("[Content_Types].xml"))
    for part, kind in [(thread_path, "application/vnd.ms-excel.threadedcomments+xml"), (person_path, "application/vnd.ms-excel.person+xml")]:
        assert types.xpath("ct:Override[@PartName=$part and @ContentType=$kind]", namespaces=tns, part="/" + part, kind=kind)
    person_doc = etree.fromstring(archive.read(person_path))
    thread_doc = etree.fromstring(archive.read(thread_path))
    assert person_doc.tag == "{" + tns["t"] + "}personList" and thread_doc.tag == "{" + tns["t"] + "}ThreadedComments"
    people = person_doc.xpath("t:person", namespaces=tns)
    assert len(people) == 1 and people[0].get("displayName") == fixture["threads"]["author"]
    records = thread_doc.xpath("t:threadedComment", namespaces=tns)
    assert [record.get("ref") for record in records] == ["B1", "B1", "C1"]
    assert [record.findtext("{" + tns["t"] + "}text") for record in records] == [fixture["threads"]["root"], fixture["threads"]["reply"], fixture["threads"]["hidden"]]
    assert all(record.get("personId") == people[0].get("id") for record in records) and records[1].get("parentId") == records[0].get("id")
    media = [name for name in archive.namelist() if name.startswith("xl/media/")]
    assert len(media) == 2
    [png_path] = [name for name in media if name.endswith(".png")]
    [jpeg_path] = [name for name in media if name.endswith(".jpeg")]
    assert archive.read(png_path).startswith(b"\x89PNG\r\n\x1a\n")
    assert archive.read(jpeg_path) == jpeg
    drawing_rel_path = "xl/drawings/_rels/drawing1.xml.rels"
    drawing_rels = etree.fromstring(archive.read(drawing_rel_path))
    [jpeg_rel] = [child for child in drawing_rels if child.get("Target", "").lstrip("/") == jpeg_path]
    assert jpeg_rel.get("Type") == workbook_ns["r"] + "/image" and jpeg_rel.get("TargetMode", "Internal") == "Internal"
    drawing = etree.fromstring(archive.read("xl/drawings/drawing1.xml"))
    dml = {"xdr": "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing", "a": "http://schemas.openxmlformats.org/drawingml/2006/main", "r": workbook_ns["r"]}
    linked = drawing.xpath("xdr:oneCellAnchor/xdr:pic/xdr:blipFill/a:blip[@r:embed=$id]", namespaces=dml, id=jpeg_rel.get("Id"))
    assert len(linked) == 1
print(f"{mode}: openpyxl and lxml verified cached/uncached charts, PNG and progressive JPEG")
