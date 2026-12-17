#!/usr/bin/env python3
"""🧭 Inventory declared commands, windows and selections; run authored journeys only."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import uuid

sys.dont_write_bytecode = True
TICKET = Path(__file__).resolve().parent
ROOT = Path(__file__).resolve().parents[7]
GENERATED = TICKET / "🗑️generated"
NOTE_ID = "note.s.note.note@1/*#editor.cmd.addBlock"
CASES = {
    "note-add-block": {"plugin": "note", "capability": NOTE_ID, "flow": "e2e-actions", "input": {"kind": "text"}, "assertions": "revision transitions and snapshot changes across invoke, undo and redo"},
    "note-grid-visible": {"plugin": "note", "capability": "note.s.note.note@1/*#editor.cmd.setGridVisible", "flow": "note-grid", "input": {}, "documentWrite": "setGridVisible", "assertions": "guest mutation receipt and exact revision transition"},
    "bim-create-workset": {"plugin": "bim", "capability": "bim.s.bim.model@1/*#editor.cmd.createEntity", "flow": "e2e-bim-mutation", "input": {"kind": "workset"}, "namePrefix": "MCP verification ", "assertions": "changed revision and persisted workset in the snapshot"},
}


def load_lifecycle():
    spec = importlib.util.spec_from_file_location("component_lifecycle", TICKET / "component-lifecycle.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def declarations(descriptor):
    manifest = descriptor["manifest"]
    plugin = manifest["pluginId"]
    result = {"commands": [], "windows": [], "selections": []}
    def command(capability, kind, **owner):
        result["commands"].append({"id": capability, "kind": kind, **owner, "coverage": "uncovered"})
    for row in manifest.get("commands", []):
        command(f"{plugin}.cmd.{row['id']}", "plugin-command")
    for app in manifest.get("apps", []):
        app_id = app["id"]
        prefix = f"{plugin}.{app_id}"
        for row in app.get("commands", []):
            command(f"{prefix}.cmd.{row['id']}", "app-command", appId=app_id)
        for row in app.get("actions", []):
            command(f"{prefix}.{row['id']}", "action", appId=app_id)
        for mode in app.get("modes", []):
            for row in mode.get("commands", []):
                command(f"{prefix}.mode.{mode['id']}.{row['id']}", "mode-command", appId=app_id, modeId=mode['id'])
        for window in app.get("windowKinds", []):
            owner = {"appId": app_id, "windowKindId": window["id"], "coverage": "uncovered"}
            result["windows"].append(owner)
            for row in window.get("actions", []):
                command(f"{prefix}.{row['id']}", "window-action", appId=app_id, windowKindId=window['id'])
            for interaction in window.get("interactions", []):
                result["selections"].append({**owner, "interactionId": interaction})
    for key in result:
        result[key].sort(key=lambda row: json.dumps(row, sort_keys=True))
    return result


def inventory_for(row):
    """📚 Read the authored surface even before its model is published."""
    plugin = row["pluginId"]
    path = (ROOT / row["cratePath"]).parents[1] / "🔣️.json"
    item = {"pluginId": plugin, "modelState": row["modelState"],
            "commands": "unknown", "windows": "unknown", "selections": "unknown", "lifecycle": "separate"}
    try:
        raw_descriptor = path.read_bytes()
        descriptor = json.loads(raw_descriptor)
        if descriptor["manifest"]["pluginId"] != plugin:
            raise ValueError(f"{path.relative_to(ROOT)} belongs to a different publisher")
        item.update(declarations(descriptor))
        item["descriptorSource"] = "authored"
        item["descriptorPath"] = str(path.relative_to(ROOT))
        item["descriptorSha256"] = hashlib.sha256(raw_descriptor).hexdigest()
    except (OSError, KeyError, ValueError, TypeError, IndexError) as error:
        item["reason"] = f"authored descriptor unavailable: {error}"
    return item


def verify_case_records(case, records):
    if not records or records[-1].get("summary", {}).get("verdict") != "PASS":
        raise ValueError("journey has no passing terminal summary")
    prepares = [r for r in records[:-1] if r.get("call", {}).get("name") == "action_prepare" and r.get("reply", {}).get("capabilityId") == case["capability"]]
    invokes = [r for r in records[:-1] if r.get("call", {}).get("name") == "action_invoke" and r.get("reply", {}).get("capabilityId") == case["capability"]]
    if not prepares or len(invokes) != 1 or invokes[0]["reply"].get("status") != "SUCCEEDED":
        raise ValueError("journey did not execute the exact authored command")
    actual = prepares[0]["call"]["arguments"].get("input")
    expected = case["input"]
    if not isinstance(actual, dict) or any(actual.get(key) != value for key, value in expected.items()) or (set(actual) != set(expected) | ({"name"} if "namePrefix" in case else set())) or ("namePrefix" in case and (not isinstance(actual.get("name"), str) or not actual["name"].startswith(case["namePrefix"]) or len(actual["name"]) == len(case["namePrefix"]))):
        raise ValueError("journey did not execute the exact authored command and input")
    if "documentWrite" in case:
        prepared, invoked = prepares[0]["reply"], invokes[0]["reply"]
        report = invoked["untrusted"]["content"]
        before, after = invoked["revisionBefore"], invoked["revisionAfter"]
        if (report["previewedAction"] != case["documentWrite"] or int(report["documentOps"]) <= 0
                or before != prepared["expectedRevision"] or before["artifactId"] != after["artifactId"]
                or int(after["cursor"]) <= int(before["cursor"])):
            raise ValueError("journey did not report a document write at the prepared revision")


def sha256_file(path):
    """🔏 Hash exactly the retained evidence bytes."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def launch_digests(binary, model):
    """📦 Bind the explicit gateway and model files selected by the journey."""
    root = Path(model["root"])
    digests = {
        "executableSha256": sha256_file(binary),
        "descriptorSha256": sha256_file(root / "🔣️.json"),
        "componentSha256": sha256_file(root / "📦️component.wasm"),
    }
    if "preparedActor" in model:
        actor = root / "📦️actor.semio"
        size = actor.stat().st_size
        sha256 = sha256_file(actor)
        if model["preparedActor"] != {"imageBytes": size, "imageSha256": sha256}:
            raise ValueError("prepared actor bytes do not match the selected model")
        digests["preparedActorSha256"] = sha256
    return digests


def snapshot_model(model, destination):
    """📸 Keep the selected model available for the gateway and the evidence check."""
    root = Path(model["root"])
    destination.mkdir()
    files = ["🔣️.json", "📦️component.wasm"]
    if "preparedActor" in model:
        files.append("📦️actor.semio")
    for name in files:
        shutil.copyfile(root / name, destination / name)
    return {**model, "root": str(destination)}


def run_case(case, row, binary, output):
    if row["modelState"] not in ("raw", "prepared"):
        raise ValueError(f"model state is {row['modelState']}")
    env_file = GENERATED / f"tested-model-{case['plugin']}.json"
    model_specification = json.loads(json.loads(env_file.read_text(encoding="utf-8"))["SEMIO_MCP_COMPONENT_MODELS"])
    model, = model_specification["models"]
    descriptor = json.loads((Path(model["root"]) / "🔣️.json").read_text(encoding="utf-8"))
    if (model["pluginId"] != case["plugin"] or model["cratePath"] != row["cratePath"]
            or descriptor["manifest"]["pluginId"] != case["plugin"]
            or not any(command["id"] == case["capability"] for command in declarations(descriptor)["commands"])):
        raise ValueError("the staged descriptor does not declare this capability for the selected publisher")
    digests = launch_digests(binary, model)
    output.mkdir(parents=True)
    model = snapshot_model(model, output / "model")
    if launch_digests(binary, model) != digests:
        raise ValueError("gateway or model bytes changed while retaining them")
    selected_model = output / "selected-model.json"
    model_specification["models"] = [model]
    selected_model.write_text(json.dumps({"SEMIO_MCP_COMPONENT_MODELS": json.dumps(model_specification)}), encoding="utf-8")
    catalog = output / "catalog-observation.json"
    env = dict(os.environ, NATIVE_MODEL_ENV=str(selected_model), NATIVE_BINARY=str(binary), PROBE_OUTPUT_DIR=str(output), PROBE_CATALOG_OBSERVATION=str(catalog), PYTHONDONTWRITEBYTECODE="1")
    env.pop("PREPARED_ACTORS", None)
    log = output / "journey.log"
    with log.open("w", encoding="utf-8") as stream:
        result = subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", "-B", str(TICKET / "model-session.py"), case["flow"]], cwd=ROOT, env=env, stdout=stream, stderr=subprocess.STDOUT, timeout=2460)
    if result.returncode:
        raise ValueError(f"instrumented journey exited {result.returncode}; see {log}")
    replies = output / f"model-{case['flow']}.jsonl"
    records = [json.loads(line) for line in replies.read_text(encoding="utf-8").splitlines()]
    verify_case_records(case, records)
    if launch_digests(binary, model) != digests:
        raise ValueError("gateway or model bytes changed during the journey")
    catalog_hash = json.loads(catalog.read_text(encoding="utf-8"))["catalogHash"]
    return {
        "case": case["flow"], "replies": str(replies), "assertions": "exact capability and input, " + case["assertions"],
        "observed": {"launch": "isolated-explicit", **digests, "catalogHash": catalog_hash, "repliesSha256": sha256_file(replies)},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", choices=CASES, help="execute one explicitly authored case")
    parser.add_argument("--binary", type=Path, default=GENERATED / "target/debug/semio-os-mcp")
    args = parser.parse_args()
    rows = load_lifecycle().load_roster()
    matrix = [inventory_for(row) for row in rows]
    result = {"scope": "declared capability inventory; no mounted window implied", "publishers": matrix, "cases": CASES}
    status = 0
    if args.run:
        case = CASES[args.run]
        selected = next(row for row in rows if row["pluginId"] == case["plugin"])
        target = next(row for row in matrix if row["pluginId"] == case["plugin"])
        out = GENERATED / ("journey-matrix-" + uuid.uuid4().hex[:12])
        try:
            if not args.binary.is_file(): raise ValueError("native gateway binary is missing")
            commands = target["commands"]
            if not isinstance(commands, list) or not any(command["id"] == case["capability"] for command in commands):
                raise ValueError("the authored descriptor does not declare this capability")
            evidence = run_case(case, selected, args.binary.resolve(), out)
            for command in commands:
                if command["id"] == case["capability"]:
                    command.update(coverage="passed-headless", evidence=evidence)
        except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.TimeoutExpired) as error:
            status = 1
            result["caseFailure"] = {"case": args.run, "reason": str(error), "evidenceDirectory": str(out)}
        out.mkdir(parents=True, exist_ok=True)
        (out / "matrix.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return status


if __name__ == "__main__":
    sys.exit(main())
