import base64
import json
import sys
from pathlib import Path

rows = [json.loads(line) for line in Path(sys.argv[1]).read_text().splitlines() if line.strip()]
assert rows[-1]["summary"]["verdict"] == "PASS", rows[-1]
calls = [row for row in rows if "call" in row]
assert all(row["outcome"] == "ok" for row in calls)
def records(name):
    return [row for row in calls if row["call"]["name"] == name]
created, = records("artifact_create")
opened, = records("artifact_open")
prepared, = records("action_prepare")
invoked, = records("action_invoke")
before, native, archive = records("artifact_export")
snapshot, = records("artifact_snapshot")
artifact = created["call"]["arguments"]["artifactId"]
assert created["reply"]["artifactId"] == opened["reply"]["artifactId"] == snapshot["reply"]["artifactId"] == artifact
assert created["reply"]["pluginId"] == "stdio-text" and created["reply"]["appId"] == "s.stdio.txt@utf-8/*#editor"
assert opened["reply"]["sessionDocument"]["pluginId"] == "stdio-text" and opened["reply"]["sessionDocument"]["appId"] == "s.stdio.txt@utf-8/*#editor"
expected_capability = "stdio-text.s.stdio.txt@utf-8/*#editor.cmd.insertSnapshotValue"
assert prepared["reply"]["capabilityId"] == invoked["reply"]["capabilityId"] == expected_capability
assert invoked["reply"]["status"] == "SUCCEEDED"
assert prepared["reply"]["expectedRevision"] == invoked["reply"]["revisionBefore"] != invoked["reply"]["revisionAfter"]
expected = prepared["call"]["arguments"]["input"]["value"].encode("utf-8")
def content(row):
    reply = row["reply"]
    data = base64.b64decode(reply["untrusted"]["content"]["contentBase64"], validate=True)
    assert reply["artifactId"] == artifact and reply["pluginId"] == "stdio-text" and reply["contentBytes"] == len(data)
    return data
assert before["reply"]["format"] == native["reply"]["format"] == "artifact:native"
assert content(before) == b"", "fresh genesis changed; do not assume append produces only the inserted text"
assert expected and content(native) == expected
assert archive["reply"]["format"] == "artifact:out" and content(archive)
for name in ("pack", "spr"):
    body = snapshot["reply"]["untrusted"]["content"]
    decoded = base64.b64decode(body[name + "Base64"], validate=True)
    assert decoded and len(decoded) == snapshot["reply"][name + "Bytes"]
print("UTF-8 editor mutation, revision, owner, native bytes and archive verified")
