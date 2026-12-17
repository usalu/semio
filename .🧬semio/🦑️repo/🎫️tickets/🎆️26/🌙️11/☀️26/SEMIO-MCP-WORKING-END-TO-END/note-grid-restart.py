#!/usr/bin/env python3
"""🔄️ Verify a retained Note grid edit against the real gateway after reopening its workspace."""

import base64
import json
import os
from pathlib import Path
import subprocess
import sys


ticket = Path(__file__).resolve().parent
run = Path(sys.argv[1]).resolve()
assert run.is_relative_to(ticket / "🗑️generated"), "expected a ticket-owned journey"
records = [json.loads(line) for line in (run / "model-note-grid.jsonl").read_text().splitlines()]
assert records[-1]["summary"]["verdict"] == "PASS"
invoked, = (row["reply"] for row in records[:-1] if row["call"]["name"] == "action_invoke")
assert invoked["capabilityId"] == "note.s.note.note@1/*#editor.cmd.setGridVisible"
revision = invoked["revisionAfter"]
artifact_id = revision["artifactId"]
workspace, = run.glob("flow-*")
history_uri = f"semio://artifact/{artifact_id}/history"
fixture = run / "restart-calls.jsonl"
fixture.write_text("".join(json.dumps(call) + "\n" for call in (
    {"name": "artifact_open", "arguments": {"artifactId": artifact_id}, "expect": "ok"},
    {"method": "resources/read", "params": {"uri": history_uri}, "expect": "ok"},
    {"name": "artifact_snapshot", "arguments": {"artifactId": artifact_id}, "expect": "ok"},
)))
environment = dict(os.environ, NATIVE_ENV=str(run / "note-grid-env.json"),
                   PROBE_FOLDER=str(workspace), PROBE_STDERR=str(run / "restart.err"),
                   S_AGENT_BRIDGE_DIR=str(run / "restart-bridge"))
log = run / "restart-replies.jsonl"
with log.open("w") as stream:
    subprocess.run([sys.executable, "-B", str(ticket / "🐍️probe-flow.py"), str(fixture), "60"],
                   env=environment, stdout=stream, check=True, timeout=220)
opened, history, snapshot, summary = [json.loads(line) for line in log.read_text().splitlines()]
assert opened["reply"]["sessionDocument"]["appId"] == "s.note.note@1/*#editor"
resource, = history["reply"]["contents"]
assert resource["uri"] == history_uri
edits = json.loads(resource["text"])["appliedEditIds"]
edit_id, = (value.removeprefix("edit:") for value in invoked["postconditions"] if value.startswith("edit:"))
assert edits[-1] == edit_id
assert opened["reply"]["revision"] == {"artifactId": artifact_id, "cursor": str(len(edits)), "headEditId": edit_id}
assert snapshot["reply"]["artifactId"] == artifact_id
content = snapshot["reply"]["untrusted"]["content"]
assert all(base64.b64decode(content[name], validate=True) for name in ("packBase64", "sprBase64"))
assert summary["summary"]["verdict"] == "PASS"
print("Note grid revision persisted across a real gateway restart")
