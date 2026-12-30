"""📦 Independent OOXML authoring oracle. Synthetic self-tests do not exercise product code."""
import argparse
import copy
import io
import json
import pathlib
import warnings
import zipfile
import xml.etree.ElementTree as ET

try:
    from lxml import etree as lxml
except ImportError:
    lxml = None
try:
    import openpyxl
except ImportError:
    openpyxl = None

SPEC = json.loads((pathlib.Path(__file__).parent / "xlsx-comment-authoring-cases.json").read_text())
S = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
T = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
P = "http://schemas.openxmlformats.org/package/2006/relationships"
C = "http://schemas.openxmlformats.org/package/2006/content-types"
TC = "xl/threadedComments/threadedComment1.xml"
PN = "xl/persons/person.xml"
NOTE = "xl/comments/comment1.xml"
VML = "xl/drawings/commentsDrawing1.vml"
Q = lambda ns, name: "{%s}%s" % (ns, name)

def zip_parts(parts):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name, value in parts.items():
            z.writestr(name, value)
    return out.getvalue()

def read_parts(data):
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        names = z.namelist()
        assert len(names) == len(set(names)) and z.testzip() is None, "invalid ZIP"
        return {name: z.read(name) for name in names}

def fixture(case):
    a, b, root, reply = (SPEC[x] for x in ("author", "responder", "root", "oldReply"))
    text = {
      "[Content_Types].xml": f"""<Types xmlns="{C}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="vml" ContentType="application/vnd.openxmlformats-officedocument.vmlDrawing"/><Default Extension="bin" ContentType="application/octet-stream"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/{NOTE}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml"/><Override PartName="/{TC}" ContentType="application/vnd.ms-excel.threadedcomments+xml"/><Override PartName="/{PN}" ContentType="application/vnd.ms-excel.person+xml"/></Types>""",
      "_rels/.rels": f"""<Relationships xmlns="{P}"><Relationship Id="rId1" Type="{R}/officeDocument" Target="xl/workbook.xml"/></Relationships>""",
      "xl/workbook.xml": f"""<workbook xmlns="{S}" xmlns:r="{R}"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>""",
      "xl/_rels/workbook.xml.rels": f"""<Relationships xmlns="{P}"><Relationship Id="rId1" Type="{R}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.microsoft.com/office/2017/10/relationships/person" Target="persons/person.xml"/></Relationships>""",
      "xl/worksheets/sheet1.xml": f"""<worksheet xmlns="{S}" xmlns:r="{R}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Example</t></is></c></row></sheetData><legacyDrawing r:id="rId2"/></worksheet>""",
      "xl/worksheets/_rels/sheet1.xml.rels": f"""<Relationships xmlns="{P}"><Relationship Id="rId1" Type="{R}/comments" Target="../comments/comment1.xml"/><Relationship Id="rId2" Type="{R}/vmlDrawing" Target="../drawings/commentsDrawing1.vml"/><Relationship Id="rId3" Type="http://schemas.microsoft.com/office/2017/10/relationships/threadedComment" Target="../threadedComments/threadedComment1.xml"/></Relationships>""",
      NOTE: f"""<comments xmlns="{S}"><authors><author>Legacy author</author></authors><commentList><comment ref="B1" authorId="0"><text><r><rPr><b/></rPr><t>Rich</t></r><r><t xml:space="preserve"> note &amp; text</t></r></text></comment></commentList></comments>""",
      VML: """<xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:x="urn:schemas-microsoft-com:office:excel"><v:shape id="_x0000_s1025"><x:ClientData ObjectType="Note"><x:Row>0</x:Row><x:Column>1</x:Column></x:ClientData></v:shape></xml>""",
      PN: f"""<personList xmlns="{T}"><person id="{a}" displayName="Ada" userId="ada@example.invalid" providerId="example"/><person id="{b}" displayName="Bo" userId="bo@example.invalid" providerId="example"/></personList>""",
      TC: f"""<ThreadedComments xmlns="{T}" xmlns:ext="urn:fixture:extension"><threadedComment ref="A1" id="{root}" personId="{a}" dT="2025-01-01T00:00:00Z" ext:keep="yes"><text>Check &amp; verify</text><ext:custom>preserve</ext:custom></threadedComment><threadedComment ref="A1" id="{reply}" parentId="{root}" personId="{b}" dT="2025-01-01T00:01:00Z"><text>Existing reply</text></threadedComment></ThreadedComments>"""
    }
    parts = {k:v.encode() for k,v in text.items()}
    parts["custom/opaque.bin"] = b"\x00\xffopaque\x00"
    if case == "ambiguous":
        tree = ET.fromstring(parts[TC])
        tree.append(copy.deepcopy(tree[0]))
        parts[TC] = ET.tostring(tree, encoding="utf-8")
    return zip_parts(parts)

def shape(node):
    return node.tag, dict(node.attrib), node.text or "", node.tail or "", [shape(n) for n in node]

def xml_shape(data):
    # lxml independently parses when available; ElementTree normalizes namespace prefixes.
    if lxml is not None:
        lxml.fromstring(data, lxml.XMLParser(resolve_entities=False, no_network=True))
    return shape(ET.fromstring(data))

def verify(before, after, case):
    action = next(row["action"] for row in SPEC["cases"] if row["id"] == case)
    if action == "refuse":
        assert after is None or after == before, "refusal wrote changed output"
        return
    assert after is not None, "expected output missing"
    a, b = read_parts(before), read_parts(after)
    assert a.keys() == b.keys(), "package members changed"
    for name in a:
        if name == TC:
            continue
        if name.endswith((".xml", ".rels", ".vml")):
            assert xml_shape(a[name]) == xml_shape(b[name]), "unrelated XML changed: " + name
        else:
            assert a[name] == b[name], "unrelated bytes changed: " + name
    old, new = ET.fromstring(a[TC]), ET.fromstring(b[TC])
    assert old.tag == new.tag and old.attrib == new.attrib
    old_rows, new_rows = list(old), list(new)
    assert len(new_rows) == len(old_rows) + (action == "reply"), "unexpected thread message count"
    for index, row in enumerate(old_rows):
        current = copy.deepcopy(new_rows[index])
        if action == "resolve" and row.get("id", "").lower() == SPEC["root"].lower():
            assert current.get("done") in ("1", "true"), "root not resolved"
            if "done" in row.attrib:
                current.set("done", row.get("done"))
            else:
                current.attrib.pop("done", None)
        assert shape(row) == shape(current), "original thread record changed"
    if action == "reply":
        row = new_rows[-1]
        assert row.tag == Q(T, "threadedComment")
        assert row.get("id", "").lower() == SPEC["newReply"].lower()
        assert row.get("parentId", "").lower() == SPEC["root"].lower()
        assert row.get("personId", "").lower() == SPEC["responder"].lower()
        assert row.get("ref") in (None, "A1") and row.get("dT")
        assert row.findtext(Q(T, "text")) == SPEC["text"]
    if openpyxl is not None:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            workbook = openpyxl.load_workbook(io.BytesIO(after))
        assert workbook["Data"]["B1"].comment.text == "Rich note & text"
        assert workbook["Data"]["B1"].comment.author == "Legacy author"

def synthetic(before, action):
    parts = read_parts(before)
    root = ET.fromstring(parts[TC])
    if action == "reply":
        row = ET.SubElement(root, Q(T, "threadedComment"), {"ref":"A1", "id":SPEC["newReply"], "parentId":SPEC["root"], "personId":SPEC["responder"], "dT":"2025-01-01T00:02:00Z"})
        ET.SubElement(row, Q(T, "text")).text = SPEC["text"]
    if action == "resolve":
        root[0].set("done", "1")
    parts[TC] = ET.tostring(root, encoding="utf-8")
    return zip_parts(parts)

def self_test():
    original = fixture("roundtrip")
    for case in ("roundtrip", "reply", "resolve"):
        verify(original, original if case == "roundtrip" else synthetic(original, case), case)
    verify(original, None, "stale")
    ambiguous = fixture("ambiguous")
    assert len(ET.fromstring(read_parts(ambiguous)[TC])) == 3
    verify(ambiguous, None, "ambiguous")
    bad = read_parts(synthetic(original, "reply"))
    root = ET.fromstring(bad[TC])
    root[-1].set("personId", SPEC["author"])
    bad[TC] = ET.tostring(root, encoding="utf-8")
    for changed, case in ((zip_parts(bad), "reply"), (synthetic(original, "resolve"), "stale")):
        try:
            verify(original, changed, case)
        except AssertionError:
            pass
        else:
            raise AssertionError("oracle accepted invalid " + case)
    bad_note = read_parts(original)
    bad_note[NOTE] = bad_note[NOTE].replace(b"Legacy author", b"Lost author")
    try:
        verify(original, zip_parts(bad_note), "roundtrip")
    except AssertionError:
        pass
    else:
        raise AssertionError("oracle accepted modified legacy note")
    print("oracle self-test passed; lxml=%s openpyxl=%s" % (bool(lxml), bool(openpyxl)))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--require-external", action="store_true", help="require lxml and openpyxl for acceptance")
    parser.add_argument("--make-input", choices=[row["id"] for row in SPEC["cases"]])
    parser.add_argument("--before", type=pathlib.Path)
    parser.add_argument("--after", type=pathlib.Path)
    parser.add_argument("--case", choices=[row["id"] for row in SPEC["cases"]])
    parser.add_argument("--out", type=pathlib.Path)
    args = parser.parse_args()
    if args.require_external and (lxml is None or openpyxl is None):
        parser.error("lxml and openpyxl are required for acceptance")
    if args.self_test:
        self_test()
    elif args.make_input:
        assert args.out, "--make-input requires --out"
        args.out.write_bytes(fixture(args.make_input))
    else:
        assert args.before and args.case, "--before and --case are required"
        verify(args.before.read_bytes(), args.after.read_bytes() if args.after and args.after.exists() else None, args.case)
        print("verified " + args.case)

if __name__ == "__main__":
    main()
