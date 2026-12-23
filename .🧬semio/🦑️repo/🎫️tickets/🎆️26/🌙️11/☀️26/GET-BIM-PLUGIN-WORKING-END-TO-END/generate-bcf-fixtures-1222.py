"""Writes the BCF fixtures of the file import with the standard library zip writer, a third party to the reader under test."""
import json, pathlib, random, sys, uuid, zipfile
import xml.etree.ElementTree as ET

out = pathlib.Path(sys.argv[1])
ns = uuid.UUID("6b1f3f4e-0d3a-4c1e-9a55-2f0f5b7f9c11")

def guid(name):
    return str(uuid.uuid5(ns, name))

def xml(root):
    return ET.tostring(root, encoding="utf-8", xml_declaration=True)

def leaf(parent, name, text=None, **attrs):
    node = ET.SubElement(parent, name, attrs)
    node.text = text
    return node

def version():
    root = ET.Element("Version", VersionId="2.1")
    leaf(root, "DetailedVersion", "2.1")
    return xml(root)

def topic(archive, index, component=None):
    ident, title = guid(f"topic-{index}"), f"Issue {index:02d}: Tür schwingt in die Wand"
    root = ET.Element("Markup")
    node = leaf(root, "Topic", Guid=ident, TopicStatus="Open")
    leaf(node, "Title", title)
    leaf(node, "CreationDate", "2026-12-22T08:00:00+00:00")
    leaf(node, "CreationAuthor", "ada")
    comment = leaf(root, "Comment", Guid=guid(f"comment-{index}"))
    leaf(comment, "Date", "2026-12-22T09:00:00+00:00")
    leaf(comment, "Author", "ada")
    leaf(comment, "Comment", "Please turn it")
    if component:
        view = guid(f"view-{index}")
        leaf(leaf(root, "Viewpoints", Guid=view), "Viewpoint", f"{view}.bcfv")
        info = ET.Element("VisualizationInfo", Guid=view)
        leaf(leaf(leaf(info, "Components"), "Selection"), "Component", IfcGuid=component)
        archive.writestr(f"{ident}/{view}.bcfv", xml(info), compress_type=zipfile.ZIP_DEFLATED)
    archive.writestr(f"{ident}/markup.bcf", xml(root), compress_type=zipfile.ZIP_DEFLATED)
    return title

def container(name, topics, component=None, image=0):
    with zipfile.ZipFile(out / name, "w") as archive:
        archive.writestr("bcf.version", version())
        titles = [topic(archive, index, component) for index in range(topics)]
        if image:
            archive.writestr(f"{guid('topic-0')}/snapshot.png", random.Random(1222).randbytes(image), compress_type=zipfile.ZIP_STORED)
    return sorted(titles)

titles = container("large.bcf", 40, image=1_100_000)
container("foreign.bcf", 1, component="0000000000000000000000")
container("empty.bcf", 0)
(out / "🔣️.json").write_text(json.dumps({"titles": titles, "mutations": 80, "leastBytes": 1_048_576}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
