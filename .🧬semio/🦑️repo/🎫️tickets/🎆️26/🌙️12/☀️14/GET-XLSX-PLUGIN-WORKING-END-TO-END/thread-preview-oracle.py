import json
import re
import sys
from collections import Counter
from pathlib import Path

from jsonschema import Draft202012Validator
from lxml import etree
from openpyxl.utils.cell import coordinate_to_tuple


NS = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments"
ns = {"t": NS}
prefix = Path(sys.argv[1])
load = lambda suffix: json.loads(Path(str(prefix) + suffix).read_text(encoding="utf-8"))
fixture = load(".json")
Draft202012Validator(load(".schema.json")).validate(fixture)

people = etree.Element("people")
for author in fixture["people"]:
    etree.SubElement(people, "person", id=author["id"].lower(), name=author["name"])

def guid(number):
    return f"{{00000000-0000-0000-0000-{number:012x}}}"

for case in fixture["cases"]:
    tree = etree.Element(f"{{{NS}}}ThreadedComments")
    for record in case["messages"]:
        person = record["person"]
        author = people[person].get("id") if person < len(people) else guid(999)
        node = etree.SubElement(tree, f"{{{NS}}}threadedComment", id=guid(record["id"]), personId=author)
        for key in ("ref", "done"):
            if key in record:
                node.set(key, str(record[key]).lower() if key == "done" else record[key])
        if "parent" in record:
            node.set("parentId", guid(record["parent"]))
        if "text" in record:
            etree.SubElement(node, f"{{{NS}}}text").text = record["text"]
    tree = etree.fromstring(etree.tostring(tree))

    ids = Counter(tree.xpath("t:threadedComment/@id", namespaces=ns))
    anchors = [node for node in tree.xpath("t:threadedComment[@ref and not(@parentId)]", namespaces=ns)
               if ids[node.get("id")] == 1 and re.fullmatch(r"[A-Z]+[0-9]+", node.get("ref"))]
    refs = Counter(node.get("ref") for node in anchors)
    results = []
    for head in sorted(anchors, key=lambda node: coordinate_to_tuple(node.get("ref"))):
        ref = head.get("ref")
        row, column = coordinate_to_tuple(ref)
        if refs[ref] != 1 or row in case["hiddenRows"] or column - 1 in case["hiddenColumns"]:
            continue
        replies = tree.xpath("t:threadedComment[@parentId=$parent and (not(@ref) or @ref=$ref)]",
                             namespaces=ns, parent=head.get("id"), ref=ref)
        for node in [head, *replies]:
            body = node.xpath("string(t:text)", namespaces=ns)
            if not body.strip() or ids[node.get("id")] != 1:
                continue
            author = people.xpath("string(person[@id=$id]/@name)", id=node.get("personId"))
            role = "reply" if node is not head else "resolved" if head.get("done") == "true" else "open"
            results.append([ref, author, role, body])
    assert results[:4] == case["expected"], (case["id"], results)
    print(case["id"], len(case["expected"]))
