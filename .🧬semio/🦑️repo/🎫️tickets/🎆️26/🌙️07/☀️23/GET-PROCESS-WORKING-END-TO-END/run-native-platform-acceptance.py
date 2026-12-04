import argparse
import json
import os
import re
from pathlib import Path
import subprocess
import time


PLATFORMS = {"linux": "linux-x64", "windows": "win32-x64"}
PROCESS = Path("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
SUITES = {
    "viewer": PROCESS / "👁️viewer/🧪️tests/🔬️unit/🦀️.rs",
    "mesh": PROCESS / "✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🧪️tests/🧱️mesh-import/🦀️.rs",
}


def ready_workers(document, platform):
    return [row["origin"] for row in document["sections"]["workers"]["rows"]
            if row["platform"] == platform and row["liveness"] == "ready"
            and row["stage"] == "workspace" and row["stageIndex"] == row["stageCount"]]


def operation_records(output):
    for line in output.splitlines():
        try:
            record = json.loads(line)
        except ValueError:
            continue
        if isinstance(record, dict) and record.get("version") == 1 and record.get("operation") == "test-file":
            yield record


def placement_refused(output):
    for record in operation_records(output):
        fault = record.get("fault", {})
        if fault.get("code") == "unavailable" and fault.get("en", "").startswith("no worker could take the operation:"):
            return True
    return False


def native_verdict(output, path, expected=None):
    receipts = [record for record in operation_records(output) if record.get("kind") == "done"]
    if len(receipts) != 1:
        raise ValueError(f"{path}: expected one completed test-file receipt")
    receipt = receipts[0]
    worker = receipt.get("worker")
    operation = receipt.get("result") or {}
    if not worker or operation.get("origin") != worker or operation.get("status") != "done" or operation.get("exitCode") != 0:
        raise ValueError(f"{path}: invalid worker completion")
    result = operation.get("result") or {}
    if result.get("status") != "passed" or result.get("counts") != {"passed": 1, "failed": 0, "skipped": 0, "notRun": 0}:
        raise ValueError(f"{path}: expected exactly one passing file result")
    rows = result.get("files", [])
    if len(rows) != 1:
        raise ValueError(f"{path}: ambiguous file results")
    row = rows[0]
    name = row.get("file", "").replace(chr(92), "/")
    if name != path.as_posix() or row.get("mode") != "cargo" or row.get("suite") != "cargo-test" or row.get("status") != "passed":
        raise ValueError(f"{path}: result does not cover the requested native Cargo route")
    passed = row.get("pass")
    if type(passed) is not int or passed <= 0 or row.get("fail") != 0 or row.get("ranOn") is not None or row.get("unverified"):
        raise ValueError(f"{path}: no verified local test count")
    verdict = {"worker": worker, "file": name, "pass": passed, "operationSeconds": operation.get("seconds")}
    if expected is not None:
        evidence = operation.get("nativeSource")
        signature = operation.get("nativeSignature")
        terminal = evidence.get("terminal") if isinstance(evidence, dict) else None
        if (not isinstance(terminal, dict)
                or {key: value for key, value in evidence.items() if key != "terminal"} != expected
                or not isinstance(signature, str) or not re.fullmatch(r"[A-Za-z0-9_-]{86}", signature)
                or terminal.get("version") != 1
                or not re.fullmatch(r"[a-f0-9]{32}", str(terminal.get("token")))
                or not re.fullmatch(r"sha256:[a-f0-9]{64}", str(terminal.get("snapshotDigest")))
                or not re.fullmatch(r"[a-f0-9]{64}", str(terminal.get("resultSha256")))):
            raise ValueError(f"{path}: native source receipt does not match the requested identity")
        verdict["nativeSource"] = evidence
    return verdict


def source_requests(path, platform):
    sources = json.loads(path.read_text(encoding="utf-8"))
    os_name, arch = PLATFORMS[platform].split("-")
    if not isinstance(sources, dict) or set(sources) != set(SUITES):
        raise ValueError("Held source input requires a selected identity for each native suite")
    for identity in sources.values():
        if (not isinstance(identity, dict) or set(identity) != {"version", "algorithm", "digest", "files"}
                or type(identity["version"]) is not int or identity["version"] != 1
                or identity["algorithm"] != "sha256-path-content-v1"
                or not isinstance(identity["digest"], str) or not re.fullmatch(r"[a-f0-9]{64}", identity["digest"])
                or type(identity["files"]) is not int or identity["files"] <= 0):
            raise ValueError("Invalid selected source identity")
    return {name: {"version": 1, "source": identity, "platform": os_name, "arch": arch}
            for name, identity in sources.items()}


def verify(output, requests=None):
    verdicts = {}
    for name, path in SUITES.items():
        statuses = sorted(output.glob(f"{name}-*.status"), key=lambda file: int(file.stem.rsplit("-", 1)[1]))
        if not statuses or statuses[-1].read_text().strip() != "0":
            raise ValueError(f"{name}: no successful terminal attempt")
        last = statuses[-1]
        verdicts[name] = native_verdict(last.with_suffix(".log").read_text(errors="replace"), path, (requests or {}).get(name))
    return verdicts


def run(platform, output, requests=None):
    output.mkdir(parents=True, exist_ok=True)
    with (output / "owner.pid").open("x") as owner:
        owner.write(f"{os.getpid()}\n")
    exit_code = 0
    for name, path in SUITES.items():
        attempt = 0
        while True:
            try:
                status = subprocess.run(["repo", "fleet", "status", "--json", "--section=workers"],
                                        capture_output=True, text=True, timeout=30, check=True)
                workers = ready_workers(json.loads(status.stdout), platform)
            except (subprocess.SubprocessError, ValueError, KeyError) as error:
                print(f"{platform} {name} readiness unavailable: {error}", flush=True)
                time.sleep(60)
                continue
            if not workers:
                diagnostic = status.stderr.strip()
                waiting = f"readiness unavailable: {diagnostic}" if diagnostic else "waiting for workspace-ready worker"
                print(f"{platform} {name} {waiting}", flush=True)
                time.sleep(60)
                continue
            attempt += 1
            command = ["repo", "fleet", "run", "--on=any", f"--platform={PLATFORMS[platform]}",
                       "test-file", "--json", path.as_posix()]
            expected = (requests or {}).get(name)
            environment = os.environ | {"SEMIO_FLEET_RUN_WIRE": "1"}
            environment.pop("SEMIO_FLEET_NATIVE_SOURCE", None)
            if expected is not None:
                environment["SEMIO_FLEET_NATIVE_SOURCE"] = json.dumps(expected)
            print(f"{platform} {name} attempt {attempt}; workspace-ready workers {workers}", flush=True)
            log = output / f"{name}-{attempt}.log"
            with log.open("x") as stream:
                result = subprocess.run(command, stdout=stream, stderr=subprocess.STDOUT,
                                        env=environment)
            status = result.returncode
            text = log.read_text(errors="replace")
            if status == 0:
                try:
                    native_verdict(text, path, expected)
                except ValueError as error:
                    print(f"{platform} {name} receipt refused: {error}", flush=True)
                    status = 1
            (output / f"{name}-{attempt}.status").write_text(f"{status}\n")
            if status != 2 or not placement_refused(text):
                exit_code = exit_code or status
                break
            time.sleep(120)
    return exit_code


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("platform", choices=PLATFORMS)
    parser.add_argument("output", type=Path)
    parser.add_argument("--verify", action="store_true")
    parser.add_argument("--source-requests", type=Path)
    args = parser.parse_args()
    requests = source_requests(args.source_requests, args.platform) if args.source_requests is not None else None
    if args.verify:
        print(json.dumps({"platform": args.platform, "verdicts": verify(args.output, requests)}, ensure_ascii=False))
    else:
        raise SystemExit(run(args.platform, args.output, requests))
