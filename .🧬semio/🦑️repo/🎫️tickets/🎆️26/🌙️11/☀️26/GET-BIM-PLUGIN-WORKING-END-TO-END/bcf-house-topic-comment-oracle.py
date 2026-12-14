from datetime import datetime
import hashlib
import json
from pathlib import Path
import sys
import uuid
from xml.etree import ElementTree
from zipfile import ZipFile

source, archive = map(Path, sys.argv[1:])
assert hashlib.sha256(source.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
assert hashlib.sha256(archive.read_bytes()).hexdigest() == "8826674b6aa57ef144a0725107def78f7e09bb4b63ef95d65ea5c07f20ad8c3e"
model = json.loads(source.read_text())
[issue_id] = model["issues"]
issue = model["issues"][issue_id]
with ZipFile(archive) as container:
    [markup_path] = [name for name in container.namelist() if name.endswith("/markup.bcf")]
    markup = ElementTree.fromstring(container.read(markup_path))
    [reference] = markup.findall("Viewpoints")
    viewpoint = reference.attrib["Guid"]
    assert str(uuid.UUID(viewpoint)) == viewpoint == "ee9e4c7c-a0d7-5f05-9f11-e0843ef6b49f"
    [name] = reference.findall("Viewpoint")
    assert name.text == viewpoint + ".bcfv"
    directory = markup_path.rsplit("/", 1)[0]
    [viewpoint_entry] = [entry for entry in container.namelist() if entry.endswith(".bcfv")]
    assert viewpoint_entry == directory + "/" + name.text
    visual = ElementTree.fromstring(container.read(viewpoint_entry))
    assert visual.tag == "VisualizationInfo" and visual.attrib["Guid"] == viewpoint
    assert len(visual.findall("./Components/Selection/Component")) == len(issue["elements"])

topic = markup.find("Topic")
assert topic is not None
assert topic.attrib == {"Guid": "66900fc5-ba9a-5f3b-9267-e0eea9b353e3", "TopicStatus": issue["status"]}
assert markup_path.startswith(topic.attrib["Guid"] + "/")
expected = [("Title", issue["title"]), ("Priority", issue["priority"])]
expected.extend(("Labels", label) for label in issue["labels"])
expected.extend((("CreationDate", issue["created"]), ("CreationAuthor", issue["author"])))
if issue["assignee"]:
    expected.append(("AssignedTo", issue["assignee"]))
if issue["description"]:
    expected.append(("Description", issue["description"]))
assert [(node.tag, node.text) for node in topic] == expected
assert datetime.fromisoformat(topic.findtext("CreationDate")).tzinfo is not None

comments = sorted(
    ((key, item) for key, item in model["issue_comments"].items() if item["issue"] == issue_id),
    key=lambda pair: (pair[1]["date"], pair[0]),
)
seen_guids = set()
for observed, (_, authored) in zip(markup.findall("Comment"), comments, strict=True):
    guid = uuid.UUID(observed.attrib["Guid"])
    assert str(guid) == observed.attrib["Guid"] and guid not in seen_guids
    seen_guids.add(guid)
    assert [(node.tag, node.text) for node in observed] == [
        ("Date", authored["date"]),
        ("Author", authored["author"]),
        ("Comment", authored["text"]),
    ]
    assert datetime.fromisoformat(observed.findtext("Date")).tzinfo is not None
print(f"Historical House BCF: {len(expected)} ordered topic fields and {len(comments)} authored comments independently verified.")
