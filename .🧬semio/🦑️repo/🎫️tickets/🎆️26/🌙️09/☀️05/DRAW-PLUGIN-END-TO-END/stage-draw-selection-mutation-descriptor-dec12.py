"""🎯 Give the Draw range selection its canonical mutation descriptor and payload."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


root = Path(sys.argv[1]) / "🗑️generated"
base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/🧬️mutations/"
owner = base + "🎯️set-domain-selection"
descriptor = owner + "/🔣️.json"
payload = owner + "/🧬️schema/🔣️.json"
with zipfile.ZipFile(root / "draw-mounted-editor-metadata-overlay-dec12.zip") as original:
    body = original.read("tree/" + descriptor)
    original_schema = json.loads(body)
    assert original_schema["title"] == "SetDomainSelection" and original_schema["required"] == ["domain"]
    implementation = original.read("tree/" + owner + "/🦀️.rs").decode()
    assert 'kind: "set-domain-selection", record: "SetDomainSelection"' in implementation
    assert "include_str!" not in implementation
with zipfile.ZipFile(root / "draw-selection-descriptor-current-dec12.zip") as evidence:
    capture = json.loads(evidence.read("manifest.json"))
    assert set(capture["live"]) == {descriptor, payload}
    assert not capture["entries"] and not capture["matches"]

template = json.loads(Path(base + "🔁️set-state/🔣️.json").read_text())
assert len(template) == 14 and template["payloadSchema"] == "🧬️schema/🔣️.json"
template.update(owner=owner, semanticKind="set-domain-selection", displayName="Set Domain Selection",
                emoji="🎯️", aggregateVariant="SetDomainSelection", textOpcode="set-domain-selection")
manifest = {"version":1,"id":"draw-selection-mutation-descriptor-dec12","lane":"agent",
            "title":"Declare Draw Domain Selection Mutation and Payload",
            "bases":{descriptor:None,payload:None},"deletes":[]}
dest = root / "draw-selection-mutation-descriptor-dec12.zip"
encoded = (json.dumps(template, indent=2, ensure_ascii=False) + "\n").encode()
with zipfile.ZipFile(dest,"x",zipfile.ZIP_DEFLATED) as stage:
    for name, content in {"stage.json":json.dumps(manifest,ensure_ascii=False).encode(),
                          "tree/" + descriptor:encoded,"tree/" + payload:body}.items():
        stage.writestr(zipfile.ZipInfo(name),content,compress_type=zipfile.ZIP_DEFLATED)
with zipfile.ZipFile(dest) as stage:
    assert stage.testzip() is None and stage.read("tree/" + payload) == body
with (root/"draw-selection-mutation-schema-check-dec12.json").open("x") as stream:
    json.dump({"descriptor":template,"payload":original_schema},stream,ensure_ascii=False)
print(json.dumps({"events":capture["eventCount"],"sha256":hashlib.sha256(dest.read_bytes()).hexdigest()}))
