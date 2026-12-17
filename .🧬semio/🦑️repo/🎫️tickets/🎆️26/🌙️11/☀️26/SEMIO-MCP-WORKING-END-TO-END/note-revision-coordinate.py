#!/usr/bin/env python3
"""🔎️ Check a reopened Note content stamp against its live action gate."""

import json
import os
from pathlib import Path
import subprocess
import sys


ticket = Path(__file__).resolve().parent
run = Path(sys.argv[1]).resolve()
output = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else run
generated = ticket / "🗑️generated"
assert run.is_relative_to(generated) and output.is_relative_to(generated), "expected a ticket-owned journey"
output.mkdir(parents=True, exist_ok=True)
records = [json.loads(line) for line in (run / "model-note-grid.jsonl").read_text().splitlines()]
assert records[-1]["summary"]["verdict"] == "PASS"
mutation, = (row["reply"] for row in records[:-1] if row["call"]["name"] == "action_invoke")
artifact_id = mutation["revisionAfter"]["artifactId"]
workspace, = run.glob("flow-*")
reference = {"artifactId": artifact_id}
app_id = "s.note.note@1/*#editor"
fixture = output / "revision-coordinate-calls.jsonl"
fixture.write_text("".join(json.dumps(call) + "\n" for call in (
    {"name": "artifact_open", "as": "opened", "arguments": reference, "expect": "ok"},
    {"name": "artifact_snapshot", "arguments": reference, "expect": "ok"},
    {"name": "action_prepare", "as": "prepared", "arguments": {
        "capabilityId": mutation["capabilityId"], "input": {},
        "target": {"artifactRef": artifact_id, "pluginId": "note", "appId": app_id},
    }, "expect": "ok"},
    {"name": "action_invoke", "arguments": {
        "preparedActionHandle": "${prepared.preparedHandle}", "expectedRevision": "${opened.contentStamp}",
    }, "expect": "INPUT_INVALID"},
    {"name": "artifact_snapshot", "arguments": reference, "expect": "ok"},
)))
model_environment = Path(os.environ.get("NOTE_REVISION_MODEL_ENV", run / "note-grid-env.json")).resolve(strict=True)
assert model_environment.is_relative_to(generated) and model_environment.is_file(), "expected a ticket-owned model environment"
environment = dict(os.environ, NATIVE_ENV=str(model_environment),
                   PROBE_FOLDER=str(workspace), PROBE_STDERR=str(output / "revision-coordinate.err"),
                   PROBE_PROGRESS=str(output / "revision-coordinate-progress.jsonl"),
                   S_AGENT_BRIDGE_DIR=str(output / "revision-coordinate-bridge"))
log = output / "revision-coordinate-replies.jsonl"
with log.open("w") as stream:
    subprocess.run([sys.executable, "-B", str(ticket / "🐍️probe-flow.py"), str(fixture), "420"],
                   env=environment, stdout=stream, check=True, timeout=1320)
opened, before, prepared, refused, after, summary = [json.loads(line) for line in log.read_text().splitlines()]
assert refused["reply"]["code"] == "INPUT_INVALID"
assert refused["call"]["arguments"]["expectedRevision"] == opened["reply"]["contentStamp"]
assert prepared["reply"]["expectedRevision"]["artifactId"] == artifact_id
assert before["reply"]["untrusted"]["content"] == after["reply"]["untrusted"]["content"]
assert summary["summary"]["verdict"] == "PASS"
print("The reopened Note content stamp failed the action guard and the canonical snapshot stayed unchanged.")
