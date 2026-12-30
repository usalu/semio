"""🧪 Ensure independent rich fixture checks reject changed cache and missing PNG."""
import subprocess
import sys
import zipfile
from pathlib import Path
from lxml import etree
here = Path(__file__).parent
out = here / "🗑️generated" / "viewer-rich-oracle-check"
out.mkdir(parents=True, exist_ok=True)
oracle = here / "viewer-rich-oracle.py"
source = out / "input.xlsx"
def check(mode, path): return subprocess.run([sys.executable, str(oracle), mode, str(path)], capture_output=True, text=True)
assert check("create", source).returncode == 0
assert check("check", source).returncode == 0
for case in ("cache", "picture", "progressive-picture", "unsupported-chart", "marker-chart", "link", "hidden", "note-relation", "note-text", "thread-relation", "reply"):
    target = out / f"{case}.xlsx"
    with zipfile.ZipFile(source) as src, zipfile.ZipFile(target, "w") as dst:
        for info in src.infolist():
            data = src.read(info.filename)
            if case == "picture" and info.filename.startswith("xl/media/") and info.filename.endswith(".png"): data = b"not png"
            if case == "progressive-picture" and info.filename.startswith("xl/media/") and info.filename.endswith(".jpeg"): data = data[:-2]
            if case == "thread-relation" and info.filename == "xl/worksheets/_rels/sheet1.xml.rels":
                doc = etree.fromstring(data)
                ns = {"p": "http://schemas.openxmlformats.org/package/2006/relationships"}
                items = doc.xpath("p:Relationship[contains(@Type, 'threadedComment')]", namespaces=ns)
                assert len(items) == 1
                items[0].set("TargetMode", "External")
                data = etree.tostring(doc)
            if case == "reply" and info.filename == "xl/threadedComments/threadedComment1.xml":
                doc = etree.fromstring(data)
                ns = {"t": "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments"}
                replies = doc.xpath("t:threadedComment[@parentId]", namespaces=ns)
                assert len(replies) == 1
                replies[0].set("parentId", "{00000000-0000-0000-0000-000000000099}")
                data = etree.tostring(doc)
            if case == "note-relation" and info.filename == "xl/worksheets/_rels/sheet1.xml.rels":
                doc = etree.fromstring(data)
                ns = {"p": "http://schemas.openxmlformats.org/package/2006/relationships"}
                notes = doc.xpath("p:Relationship[contains(@Type, 'comments')]", namespaces=ns)
                assert len(notes) == 1
                notes[0].set("TargetMode", "External")
                data = etree.tostring(doc)
            if case == "note-text" and info.filename.startswith("xl/comments/") and info.filename.endswith(".xml"):
                doc = etree.fromstring(data)
                ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
                notes = doc.xpath("s:commentList/s:comment[@ref='A1']/s:text//s:t", namespaces=ns)
                assert len(notes) == 1
                notes[0].text = "wrong note"
                data = etree.tostring(doc)
            if case == "link" and info.filename == "xl/worksheets/_rels/sheet1.xml.rels":
                doc = etree.fromstring(data)
                ns = {"p": "http://schemas.openxmlformats.org/package/2006/relationships"}
                links = doc.xpath("p:Relationship[contains(@Type, 'hyperlink')]", namespaces=ns)
                assert len(links) == 1
                links[0].set("Target", "https://example.test/other")
                data = etree.tostring(doc)
            if case == "hidden" and info.filename == "xl/worksheets/sheet1.xml":
                doc = etree.fromstring(data)
                ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
                columns = doc.xpath("s:cols/s:col[@min='3']", namespaces=ns)
                assert len(columns) == 1
                columns[0].set("hidden", "0")
                data = etree.tostring(doc)
            if case == "unsupported-chart" and info.filename == "xl/charts/chart3.xml":
                doc = etree.fromstring(data)
                ns = {"c": "http://schemas.openxmlformats.org/drawingml/2006/chart"}
                doc.xpath("//c:barChart/c:grouping", namespaces=ns)[0].set("val", "clustered")
                data = etree.tostring(doc)
            if case == "marker-chart" and info.filename == "xl/charts/chart4.xml":
                doc = etree.fromstring(data)
                ns = {"c": "http://schemas.openxmlformats.org/drawingml/2006/chart"}
                doc.xpath("//c:lineChart/c:ser/c:marker/c:symbol", namespaces=ns)[0].set("val", "circle")
                data = etree.tostring(doc)
            if case == "cache" and info.filename == "xl/charts/chart1.xml":
                doc = etree.fromstring(data)
                ns = {"c": "http://schemas.openxmlformats.org/drawingml/2006/chart"}
                doc.xpath("//c:numCache/c:pt/c:v", namespaces=ns)[0].text = "11"
                data = etree.tostring(doc)
            dst.writestr(info, data)
    assert check("check", target).returncode != 0, case
print("rich fixture rejects changed cache, PNG, progressive JPEG, links, notes, threads and visibility: pass")
