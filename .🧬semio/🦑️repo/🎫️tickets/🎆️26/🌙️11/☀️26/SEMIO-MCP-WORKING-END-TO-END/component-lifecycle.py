#!/usr/bin/env python3
"""🧭 Run isolated, evidence-checked artifact lifecycle probes for staged publishers."""
import argparse
import base64
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import uuid

sys.dont_write_bytecode = True
TICKET = Path(__file__).resolve().parent
ROOT = Path(__file__).resolve().parents[7]
GENERATED = TICKET / "🗑️generated"


def load_roster():
    spec = importlib.util.spec_from_file_location("component_roster", TICKET / "component-roster.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.roster()


def candidates(descriptor):
    apps = descriptor["manifest"]["apps"]
    editors = [(app.get("id"), app.get("dialect", {}).get("artifactKind")) for app in apps if app.get("role") == "editor"]
    return sorted(set((app, kind) for app, kind in editors if isinstance(app, str) and app and isinstance(kind, str) and kind))


def select_editor(descriptor, app_id=None):
    rows = candidates(descriptor)
    if app_id is not None:
        kinds = [kind for app, kind in rows if app == app_id]
        if len(kinds) != 1:
            raise ValueError(f"descriptor has no unique editor {app_id}")
        return {"appId": app_id, "artifactKind": kinds[0]}
    if not rows:
        raise ValueError("descriptor declares no artifact editor")
    by_kind = {kind: [app for app, candidate in rows if candidate == kind] for _, kind in rows}
    for kind in sorted(by_kind):
        if len(by_kind[kind]) == 1:
            return {"appId": by_kind[kind][0], "artifactKind": kind}
    raise ValueError("artifact_create cannot select among editors for the declared kinds")


def calls(kind, artifact):
    return [{"name": "artifact_create", "arguments": {"artifactId": artifact, "kind": kind}, "expect": "ok"},
            *[{"name": name, "arguments": {"artifactId": artifact}, "expect": "ok"} for name in ("artifact_open", "artifact_validate", "artifact_snapshot")]]


def verify(records, plugin, app, kind, artifact, selector=None):
    if len(records) != 4 or [r.get("call", {}).get("name") for r in records] != ["artifact_create", "artifact_open", "artifact_validate", "artifact_snapshot"]:
        raise ValueError("missing or reordered lifecycle replies")
    if any(r.get("outcome") != "ok" or r.get("isError") is not False for r in records):
        raise ValueError("one or more lifecycle calls failed")
    created, opened, validated, snapshot = [r["reply"] for r in records]
    if any(reply.get("artifactId") != artifact for reply in (created, opened, snapshot)):
        raise ValueError("artifact identity mismatch")
    if (created.get("status"), created.get("pluginId"), created.get("appId"), created.get("kind")) != ("SUCCEEDED", plugin, app, selector or kind):
        raise ValueError("create did not bind the exact declared owner and editor")
    binding = opened.get("sessionDocument") or {}
    if (binding.get("pluginId"), binding.get("appId"), opened.get("artifactKind")) != (plugin, app, kind):
        raise ValueError("open did not bind the exact declared owner and editor")
    if validated.get("valid") is not True:
        raise ValueError("artifact validation did not succeed")
    content = snapshot["untrusted"]["content"]
    sizes = {}
    for lane in ("pack", "spr"):
        payload = base64.b64decode(content[lane + "Base64"], validate=True)
        if not payload or len(payload) != snapshot[lane + "Bytes"]:
            raise ValueError(f"{lane} snapshot bytes missing or inconsistent")
        sizes[lane + "Bytes"] = len(payload)
    return {"artifactId": artifact, "pluginId": plugin, "appId": app, "artifactKind": kind, **sizes}


def run_one(row, binary, directory, timeout, app_id):
    plugin = row["pluginId"]
    model_env = GENERATED / f"tested-model-{plugin}.json"
    model = json.loads(json.loads(model_env.read_text(encoding="utf-8"))["SEMIO_MCP_COMPONENT_MODELS"])["models"][0]
    descriptor = json.loads((Path(model["root"]) / "🔣️.json").read_text(encoding="utf-8"))
    editor = select_editor(descriptor, app_id)
    selector = app_id or editor["artifactKind"]
    artifact = "lifecycle-" + uuid.uuid4().hex
    directory.mkdir(parents=True)
    (directory / "workspace").mkdir()
    flow = directory / "calls.jsonl"
    flow.write_text("".join(json.dumps(call, ensure_ascii=False) + "\n" for call in calls(selector, artifact)), encoding="utf-8")
    log, stderr = directory / "replies.jsonl", directory / "stderr.txt"
    env = dict(os.environ, NATIVE_BINARY=str(binary), NATIVE_ENV=str(model_env), PROBE_FOLDER=str(directory / "workspace"), PROBE_STDERR=str(stderr), S_AGENT_BRIDGE_DIR=str(directory / "bridge"), PYTHONDONTWRITEBYTECODE="1")
    with log.open("w", encoding="utf-8") as output:
        result = subprocess.run(["repo", "tools", "exec", "--light", "python3", "--", str(TICKET / "🐍️probe-flow.py"), str(flow), str(timeout)], cwd=ROOT, env=env, stdout=output, timeout=timeout + 30)
    if result.returncode:
        raise ValueError(f"probe exited {result.returncode}; see {log} and {stderr}")
    records = [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
    if not records or records[-1].get("summary", {}).get("verdict") != "PASS":
        raise ValueError(f"probe did not report PASS; see {log}")
    return {**verify(records[:-1], plugin, editor["appId"], editor["artifactKind"], artifact, selector), "declaredEditors": candidates(descriptor), "coverage": "one selected editor; other editors and commands are not tested", "replies": str(log)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", action="store_true", help="run staged models; without this flag only report readiness")
    parser.add_argument("--plugin", help="run one exact publisher while retaining all roster rows")
    parser.add_argument("--app", help="select one exact editor app ID within the requested publisher")
    parser.add_argument("--binary", type=Path, default=GENERATED / "target/debug/semio-os-mcp")
    parser.add_argument("--timeout", type=int, default=2400)
    args = parser.parse_args()
    rows = load_roster()
    if args.plugin and not any(row["pluginId"] == args.plugin for row in rows):
        parser.error("unknown publisher")
    if args.app and not args.plugin:
        parser.error("--app requires --plugin")
    if args.timeout <= 0:
        parser.error("timeout must be positive")
    run_dir = GENERATED / ("lifecycle-" + uuid.uuid4().hex[:12])
    results = []
    for index, row in enumerate(rows):
        plugin, state = row["pluginId"], row["modelState"]
        item = {"pluginId": plugin, "modelState": state, "lifecycle": "not-run", "commands": "not-tested", "mountedWindows": "not-tested"}
        if state == "missing":
            item.update(lifecycle="missing", reason="no staged model manifest")
        elif state not in ("raw", "prepared"):
            item.update(lifecycle="blocked", reason="staged model identity or integrity failed")
        elif args.plugin and args.plugin != plugin:
            item["reason"] = "not selected"
        elif not args.run:
            item["reason"] = "ready; use --run to execute"
        elif not args.binary.is_file():
            item.update(lifecycle="blocked", reason="native gateway binary is missing")
        else:
            try:
                item.update(lifecycle="passed", evidence=run_one(row, args.binary.resolve(), run_dir / str(index), args.timeout, args.app))
            except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.TimeoutExpired) as error:
                item.update(lifecycle="blocked", reason=str(error), evidenceDirectory=str(run_dir / str(index)))
        results.append(item)
    result = {"scope": "artifact lifecycle only", "registryCount": len(rows), "models": results}
    if args.run:
        run_dir.mkdir(parents=True, exist_ok=True)
        (run_dir / "matrix.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 1 if args.run and any(r["lifecycle"] != "passed" and (not args.plugin or r["pluginId"] == args.plugin) for r in results) else 0


if __name__ == "__main__":
    sys.exit(main())
