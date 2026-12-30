"""🧪 Independent, in-memory OOXML selection oracle; no Store authority is issued."""
import copy
import importlib.util
import io
import json
import pathlib
import posixpath
import uuid
import zipfile

import jsonschema
from lxml import etree

HERE = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location("comment_fixture", HERE / "xlsx-comment-ooxml-oracle.py")
fixture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixture)
cases = json.loads((HERE / "xlsx-thread-target-cases.json").read_text())
jsonschema.validate(cases, json.loads((HERE / "xlsx-thread-target-cases.schema.json").read_text()))
T, P, C = fixture.T, fixture.P, fixture.C
THREAD_REL = "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment"
PERSON_REL = "http://schemas.microsoft.com/office/2017/10/relationships/person"
THREAD_TYPE = "application/vnd.ms-excel.threadedcomments+xml"
PERSON_TYPE = "application/vnd.ms-excel.person+xml"
PARSER = etree.XMLParser(resolve_entities=False, no_network=True)
Q = lambda ns, name: "{%s}%s" % (ns, name)

def xml(data):
    if len(data) > 1024 * 1024:
        raise ValueError("part too large")
    return etree.fromstring(data, PARSER)

def identity(value):
    if value is None or len(value) != 38 or value[0] != "{" or value[-1] != "}":
        raise ValueError("invalid GUID")
    parsed = uuid.UUID(value[1:-1])
    if str(parsed) != value[1:-1].lower():
        raise ValueError("noncanonical GUID")
    return parsed

def one_relationship(parts, owner, kind, expected_type):
    relfile = posixpath.join(posixpath.dirname(owner), "_rels", posixpath.basename(owner) + ".rels")
    root = xml(parts[relfile])
    if root.tag != Q(P, "Relationships") or len(root) > 256:
        raise ValueError("invalid relationships")
    rels = [x for x in root if x.tag == Q(P, "Relationship") and x.get("Type") == kind]
    if not rels:
        return None
    if len(rels) != 1 or rels[0].get("TargetMode", "Internal") != "Internal":
        raise ValueError("ambiguous or external relationship")
    target = rels[0].get("Target", "")
    if not target or target.startswith("/") or "\\" in target or "?" in target or "#" in target:
        raise ValueError("invalid target")
    name = posixpath.normpath(posixpath.join(posixpath.dirname(owner), target))
    if name.startswith("../") or name not in parts:
        raise ValueError("missing target")
    types = xml(parts["[Content_Types].xml"])
    entries = [x.get("ContentType") for x in types if x.tag == Q(C, "Override") and x.get("PartName") == "/" + name]
    if entries != [expected_type]:
        raise ValueError("content type mismatch")
    return name

def project(data, selection, captured_revision, current_revision):
    if captured_revision != current_revision:
        return "refused", None
    try:
        parts = fixture.read_parts(data)
        sheet = "xl/worksheets/sheet1.xml"
        thread_path = one_relationship(parts, sheet, THREAD_REL, THREAD_TYPE)
        if thread_path is None:
            return "absent", None
        person_path = one_relationship(parts, "xl/workbook.xml", PERSON_REL, PERSON_TYPE)
        if person_path is None:
            raise ValueError("missing persons")
        thread_root, person_root = xml(parts[thread_path]), xml(parts[person_path])
        if thread_root.tag != Q(T, "ThreadedComments") or person_root.tag != Q(T, "personList"):
            raise ValueError("foreign root")
        if len(thread_root) > 256 or len(person_root) > 256:
            raise ValueError("record bound")
        people = [identity(x.get("id")) for x in person_root if x.tag == Q(T, "person")]
        if len(people) != len(set(people)):
            raise ValueError("ambiguous person")
        messages = []
        seen = set()
        for index, row in enumerate(thread_root):
            if row.tag != Q(T, "threadedComment"):
                continue
            mid, person = identity(row.get("id")), identity(row.get("personId"))
            parent = identity(row.get("parentId")) if row.get("parentId") is not None else None
            if mid in seen or person not in people:
                raise ValueError("ambiguous or unknown identity")
            seen.add(mid)
            messages.append((index, row, mid, parent, person))
        roots = {mid:(row, index, person) for index,row,mid,parent,person in messages if parent is None}
        root_refs = [row.get("ref") for row, _, _ in roots.values()]
        if len(root_refs) != len(set(root_refs)):
            raise ValueError("ambiguous root cell")
        for index,row,mid,parent,person in messages:
            if parent is None:
                if not row.get("ref"):
                    raise ValueError("root missing reference")
            else:
                root = roots.get(parent)
                if root is None or row.get("ref") not in (None, root[0].get("ref")):
                    raise ValueError("invalid parent")
        selected = [(index,row,mid,person) for index,row,mid,parent,person in messages if parent is None and row.get("ref") == selection]
        if len(selected) > 1:
            raise ValueError("ambiguous cell")
        if not selected:
            return "absent", None
        index,row,mid,person = selected[0]
        if row.get("done") not in (None, "0", "1", "false", "true"):
            raise ValueError("invalid resolve state")
        return "target", (thread_path, person_path, index, str(mid), str(person))
    except (ValueError, KeyError, etree.XMLSyntaxError):
        return "refused", None

def changed(base, name):
    parts = fixture.read_parts(base)
    comments, people = xml(parts[fixture.TC]), xml(parts[fixture.PN])
    relations_path = "xl/worksheets/_rels/sheet1.xml.rels"
    relations = xml(parts[relations_path])
    if name == "duplicate-root-id":
        comments.append(copy.deepcopy(comments[0]))
    elif name == "duplicate-root-ref":
        row = copy.deepcopy(comments[0]); row.set("id", fixture.SPEC["newReply"]); comments.append(row)
    elif name == "duplicate-person-id":
        people.append(copy.deepcopy(people[0]))
    elif name == "unknown-person-id":
        comments[0].set("personId", "{00000000-0000-0000-0000-000000000099}")
    elif name == "malformed-root-id":
        comments[0].set("id", "{bad}")
    elif name == "malformed-person-id":
        comments[0].set("personId", "{bad}")
    elif name == "orphan-reply":
        comments[1].set("parentId", "{00000000-0000-0000-0000-000000000099}")
    elif name == "contradictory-reply-ref":
        comments[1].set("ref", "C1")
    elif name == "external-thread-target":
        next(x for x in relations if x.get("Type") == THREAD_REL).set("TargetMode", "External")
    elif name == "duplicate-thread-relationship":
        relations.append(copy.deepcopy(next(x for x in relations if x.get("Type") == THREAD_REL)))
    elif name == "oversized-records":
        for _ in range(257):
            comments.append(copy.deepcopy(comments[0]))
    parts[fixture.TC] = etree.tostring(comments)
    parts[fixture.PN] = etree.tostring(people)
    parts[relations_path] = etree.tostring(relations)
    return fixture.zip_parts(parts)

def main():
    before = fixture.fixture("roundtrip")
    for row in cases["cases"]:
        archive = changed(before, row["change"])
        before_parts = fixture.read_parts(archive)
        actual, target = project(archive, row["selection"], "revision-1", "revision-2" if row["change"] == "stale-revision" else "revision-1")
        assert actual == row["outcome"], (row["id"], actual)
        if actual == "target":
            assert target == (fixture.TC, fixture.PN, 0, str(identity(fixture.SPEC["root"])), str(identity(fixture.SPEC["author"])))
            value = {"version":1, "baseRevision":"a"*64, "workbookPart":"xl/workbook.xml", "worksheetPart":"xl/worksheets/sheet1.xml", "threadPart":target[0], "personPart":target[1], "rootNodeIndex":target[2], "rootId":"{"+target[3]+"}", "rootPersonId":"{"+target[4]+"}", "cell":{"row":1,"column":0}, "resolved":False}
            jsonschema.validate(value, json.loads((HERE / "xlsx-thread-target.schema.json").read_text()))
        assert fixture.read_parts(archive)[fixture.NOTE] == before_parts[fixture.NOTE]
        assert fixture.read_parts(archive)[fixture.VML] == before_parts[fixture.VML]
    print("lxml/jsonschema original OOXML oracle passed %d cases" % len(cases["cases"]))

if __name__ == "__main__":
    main()
