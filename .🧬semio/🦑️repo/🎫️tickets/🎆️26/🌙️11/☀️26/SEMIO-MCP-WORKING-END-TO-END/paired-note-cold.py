#!/usr/bin/env python3
"""🧪️ Compare cold prepares of the same isolated Note before and after one real edit."""
import base64
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

TICKET = Path(__file__).resolve().parent
GENERATED = (TICKET / "🗑️generated").resolve()
PROBE = TICKET / "🐍️probe-flow.py"
CAPABILITY = "note.s.note.note@1/*#editor.cmd.setGridVisible"
APP = "s.note.note@1/*#editor"


def pair(reply, artifact):
    assert reply["artifactId"] == artifact
    body = reply["untrusted"]["content"]
    pack, spr = (base64.b64decode(body[key], validate=True) for key in ("packBase64", "sprBase64"))
    assert pack and spr and reply["packBytes"] == len(pack) and reply["sprBytes"] == len(spr)
    digest = hashlib.sha256(b"semio.mcp.snapshot-content/v1\0" + struct.pack(">Q", len(pack)) + pack + struct.pack(">Q", len(spr)) + spr).hexdigest()
    stamp = {"kind": "snapshot-content/v1", "artifactId": artifact, "contentSha256": digest}
    assert reply["contentStamp"] == stamp
    return pack, spr, stamp


def accepted(outcome, unchanged, cancelled):
    return unchanged and (outcome == "ok" or outcome == "BUDGET_EXCEEDED" and cancelled)


def pair_summary(value):
    pack, spr, stamp = value
    return {"packBytes": len(pack), "sprBytes": len(spr), "packSha256": hashlib.sha256(pack).hexdigest(), "sprSha256": hashlib.sha256(spr).hexdigest(), "stamp": stamp}


def run_probe(root, workspace, name, calls, timeout):
    call_file, result_file, stderr_file = (root / f"{name}.{suffix}" for suffix in ("calls.jsonl", "jsonl", "err"))
    call_file.write_text("".join(json.dumps(call) + "\n" for call in calls), encoding="utf-8")
    environment = dict(os.environ, PROBE_FOLDER=str(workspace), PROBE_STDERR=str(stderr_file), PROBE_PROGRESS=str(root / f"{name}.progress.jsonl"), S_AGENT_BRIDGE_DIR=str(root / f"{name}.bridge"), SEMIO_LOAD_TRACE="1")
    with result_file.open("w", encoding="utf-8") as output:
        completed = subprocess.run([sys.executable, "-B", str(PROBE), str(call_file), str(timeout)], env=environment, stdout=output, timeout=timeout + 90, check=False)
    rows = [json.loads(line) for line in result_file.read_text(encoding="utf-8").splitlines() if line.strip()]
    assert completed.returncode == 0 and rows[-1]["summary"]["verdict"] == "PASS", (name, completed.returncode, rows[-1] if rows else None)
    return rows[:-1], stderr_file


def call(name, arguments, expect="ok", save=None):
    row = {"name": name, "arguments": arguments}
    if expect is not None:
        row["expect"] = expect
    if save is not None:
        row["as"] = save
    return row


def cold(root, workspace, name, artifact, expected):
    ref = {"artifactId": artifact}
    target = {"artifactRef": artifact, "pluginId": "note", "appId": APP}
    rows, stderr = run_probe(root, workspace, name, [call("artifact_open", ref), call("artifact_snapshot", ref), call("action_prepare", {"capabilityId": CAPABILITY, "target": target, "input": {}}, None), call("artifact_snapshot", ref)], 480)
    before, after = pair(rows[1]["reply"], artifact), pair(rows[3]["reply"], artifact)
    expected_pair, unchanged = before == expected, after == before
    result = rows[2]["outcome"]
    trace = stderr.read_text(encoding="utf-8", errors="replace")
    polls = re.findall(r"\[load-trace\] poll (\d+) at ([\d.]+)s: (\w+) (\d+)/(\d+)", trace)
    cancelled = bool(polls and polls[-1][2] == "Cancelled" and "did not settle its cancel" not in str(rows[2].get("reply", {})))
    guest_records = sum(line.startswith("[load-trace] guest archive ") for line in trace.splitlines())
    return {"outcome": result, "seconds": rows[2]["seconds"], "expectedPair": expected_pair, "pairUnchanged": unchanged, "cancelled": cancelled, "accepted": expected_pair and accepted(result, unchanged, cancelled), "before": pair_summary(before), "after": pair_summary(after), "firstPoll": polls[0] if polls else None, "lastPoll": polls[-1] if polls else None, "guestDiagnosticRecords": guest_records}


def main():
    if len(sys.argv) == 2 and sys.argv[1] == "--check-law":
        law = json.loads((TICKET / "paired-note-law.json").read_text(encoding="utf-8"))
        for row in law["cases"]:
            assert accepted(row["outcome"], row["pairUnchanged"], row["cancelled"]) == row["accepted"]
        pack, spr = b"pack", b"spr"
        digest = hashlib.sha256(b"semio.mcp.snapshot-content/v1\0" + struct.pack(">Q", len(pack)) + pack + struct.pack(">Q", len(spr)) + spr).hexdigest()
        example = {"artifactId": "fixture", "packBytes": len(pack), "sprBytes": len(spr), "contentStamp": {"kind": "snapshot-content/v1", "artifactId": "fixture", "contentSha256": digest}, "untrusted": {"content": {"packBase64": base64.b64encode(pack).decode(), "sprBase64": base64.b64encode(spr).decode()}}}
        assert pair(example, "fixture")[:2] == (pack, spr)
        example["contentStamp"]["contentSha256"] = "0" * 64
        try:
            pair(example, "fixture")
            raise RuntimeError("wrong content stamp accepted")
        except AssertionError:
            pass
        print("paired Note outcome law passed")
        return
    assert os.environ.get("PAIRED_NOTE_OPT_IN") == "yes", "set PAIRED_NOTE_OPT_IN=yes for an isolated create/edit journey"
    assert not any(os.environ.get(key) for key in ("HUB_URL", "HUB_SPACE", "HUB_CREDENTIAL_FILE")), "folder-only isolation required"
    for key in ("NATIVE_BINARY", "NATIVE_ENV"):
        assert Path(os.environ[key]).resolve(strict=True).is_file(), f"{key} must name an existing file"
    native_env = json.loads(Path(os.environ["NATIVE_ENV"]).read_text(encoding="utf-8"))
    assert native_env.get("SEMIO_LOAD_TRACE", "1") == "1", "native environment must not disable the load trace"
    GENERATED.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="paired-note-", dir=GENERATED)).resolve()
    assert max(len(str(root / suffix)) for suffix in ("baseline.progress.jsonl", "edited.progress.jsonl", "edit.bridge")) <= 256
    workspace, baseline = root / "workspace", root / "baseline"
    workspace.mkdir()
    artifact = "paired-note-" + root.name.removeprefix("paired-note-")
    ref = {"artifactId": artifact}
    target = {"artifactRef": artifact, "pluginId": "note", "appId": APP}
    seed, _ = run_probe(root, workspace, "seed", [call("artifact_create", {"artifactId": artifact, "kind": APP}), call("artifact_open", ref), call("artifact_snapshot", ref)], 480)
    initial = pair(seed[2]["reply"], artifact)
    assert not any(path.is_symlink() for path in workspace.rglob("*")), "isolated workspace must not contain links"
    shutil.copytree(workspace, baseline)
    first = cold(root, baseline, "baseline", artifact, initial)
    edit, _ = run_probe(root, workspace, "edit", [call("artifact_open", ref), call("action_prepare", {"capabilityId": CAPABILITY, "target": target, "input": {}}, save="prepared"), call("action_invoke", {"preparedActionHandle": "${prepared.preparedHandle}", "expectedRevision": "${prepared.expectedRevision}"}), call("artifact_snapshot", ref)], 900)
    assert edit[2]["reply"]["status"] == "SUCCEEDED"
    revised = pair(edit[3]["reply"], artifact)
    assert revised != initial and revised[2] != initial[2], "the genuine edit must change the stored pair and stamp"
    second = cold(root, workspace, "edited", artifact, revised)
    report = {"version": 1, "artifactId": artifact, "baseline": first, "edited": second, "editRevisionBefore": edit[2]["reply"]["revisionBefore"], "editRevisionAfter": edit[2]["reply"]["revisionAfter"], "verdict": "PASS" if first["accepted"] and second["accepted"] else "FAIL"}
    (root / "report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"report": str(root / "report.json"), "baseline": first["outcome"], "edited": second["outcome"]}))
    if report["verdict"] != "PASS":
        raise SystemExit(1)


if __name__ == "__main__":
    main()
