#!/usr/bin/env python3
"""🧪 Verifies the remote native evidence contract against SQLite JSON fields."""

from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import runpy
import sqlite3
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch


TICKET = Path(__file__).resolve().parent
GATE = runpy.run_path(str(TICKET / "run-native-platform-acceptance.py"))
CASES = json.loads((TICKET / "native-platform-verdict-cases.json").read_text(encoding="utf-8"))
HELD_CASES = json.loads((TICKET / "native-platform-held-verdict-cases.json").read_text(encoding="utf-8"))


def wire(path, fields):
    row = {"file": path.as_posix(), "mode": "cargo", "suite": "cargo-test", "status": "passed",
           "pass": 3, "fail": 0} | fields
    result = {"status": "passed", "counts": {"passed": 1, "failed": 0, "skipped": 0, "notRun": 0},
              "files": [row]}
    return {"version": 1, "operation": "test-file", "kind": "done", "worker": "g1-m04",
            "result": {"origin": "g1-m04", "status": "done", "exitCode": 0, "result": result}}


def main():
    db = sqlite3.connect(":memory:")
    for path in GATE["SUITES"].values():
        for case in CASES:
            record = wire(path, case["row"])
            expected = db.execute("""
              select status = 'passed' and path = ?2 and pass > 0 and fail = 0
                and ran_on is null and unverified = 0
              from (select json_extract(?1,'$.status') status, json_extract(?1,'$.file') path,
                    json_extract(?1,'$.pass') pass, json_extract(?1,'$.fail') fail,
                    json_extract(?1,'$.ranOn') ran_on,
                    coalesce(json_extract(?1,'$.unverified'),0) unverified)
            """, (json.dumps(record["result"]["result"]["files"][0]), path.as_posix())).fetchone()[0]
            accepted = True
            try:
                verdict = GATE["native_verdict"]("progress line\n" + json.dumps(record), path)
                assert verdict["worker"] == "g1-m04" and verdict["pass"] == 3
            except ValueError:
                accepted = False
            assert accepted == case["valid"] == bool(expected), case["name"]
        duplicate = json.dumps(wire(path, {}))
        try:
            GATE["native_verdict"](duplicate + "\n" + duplicate, path)
        except ValueError:
            pass
        else:
            raise AssertionError("multiple signed results must be refused")
    for target in GATE["PLATFORMS"].values():
        platform, arch = target.split("-")
        expected = {"version": 1, "source": {"version": 1, "algorithm": "sha256-path-content-v1",
                    "digest": "a" * 64, "files": 4}, "platform": platform, "arch": arch}
        for path in GATE["SUITES"].values():
            for case in HELD_CASES:
                record = wire(path, {})
                operation = record["result"]
                evidence = expected | {"source": expected["source"] | {"digest": case.get("sourceDigest", "a" * 64)},
                                       "platform": case.get("platform", platform), "arch": case.get("arch", arch),
                                       "terminal": {"version": 1, "token": "1" * 32,
                                                    "snapshotDigest": case.get("snapshotDigest", "sha256:" + "2" * 64),
                                                    "resultSha256": "3" * 64}}
                if not case.get("omitEvidence"):
                    operation["nativeSource"] = evidence
                if not case.get("omitSignature"):
                    operation["nativeSignature"] = "A" * 86
                oracle = db.execute("""
                  select coalesce(json_extract(?1,'$.nativeSource.source.digest') = ?2
                    and json_extract(?1,'$.nativeSource.platform') = ?3
                    and json_extract(?1,'$.nativeSource.arch') = ?4
                    and length(json_extract(?1,'$.nativeSignature')) = 86
                    and substr(json_extract(?1,'$.nativeSource.terminal.snapshotDigest'),1,7) = 'sha256:',0)
                """, (json.dumps(operation), expected["source"]["digest"], platform, arch)).fetchone()[0]
                try:
                    verdict = GATE["native_verdict"](json.dumps(record), path, expected)
                    assert verdict["nativeSource"] == evidence
                    valid = True
                except ValueError:
                    valid = False
                assert valid == case["valid"] == bool(oracle), case["name"]
    with TemporaryDirectory(prefix="native-verdict-", dir=TICKET / "🗑️generated") as scratch:
        output = Path(scratch)
        for name, path in GATE["SUITES"].items():
            (output / f"{name}-1.log").write_text(json.dumps(wire(path, {})), encoding="utf-8")
            (output / f"{name}-1.status").write_text("0\n", encoding="utf-8")
        assert set(GATE["verify"](output)) == set(GATE["SUITES"])
        (output / "viewer-2.status").write_text("1\n", encoding="utf-8")
        try:
            GATE["verify"](output)
        except ValueError:
            pass
        else:
            raise AssertionError("an earlier green receipt must not hide a later failure")
        source_file = output / "held-requests.json"
        identities = {name: {"version": 1, "algorithm": "sha256-path-content-v1",
                            "digest": digit * 64, "files": 4}
                      for name, digit in (("viewer", "a"), ("mesh", "b"))}
        source_file.write_text(json.dumps(identities), encoding="utf-8")
        selected = GATE["source_requests"](source_file, "windows")
        settlements = json.loads((TICKET / "native-platform-suite-settlement.json").read_text(encoding="utf-8"))
        attempts = []
        case = None

        def fleet(command, **options):
            if command[:3] == ["repo", "fleet", "status"]:
                ready = {"sections": {"workers": {"rows": [{"origin": "g1-m04", "platform": "windows",
                          "liveness": "ready", "stage": "workspace", "stageIndex": 5, "stageCount": 5}]}}}
                return SimpleNamespace(stdout=json.dumps(ready))
            name, path = next((name, path) for name, path in GATE["SUITES"].items()
                              if command[-1] == path.as_posix())
            expectation = json.loads(options["env"]["SEMIO_FLEET_NATIVE_SOURCE"])
            assert expectation == selected[name] and options["env"]["SEMIO_FLEET_RUN_WIRE"] == "1"
            record = wire(path, {})
            record["result"]["nativeSource"] = expectation | {"terminal": {"version": 1, "token": "1" * 32,
                "snapshotDigest": "sha256:" + "2" * 64, "resultSha256": "3" * 64}}
            if name != "viewer" or case["viewerSignature"]:
                record["result"]["nativeSignature"] = "A" * 86
            options["stdout"].write(json.dumps(record))
            attempts.append(name)
            return SimpleNamespace(returncode=case["viewerExit"] if name == "viewer" else 0)

        for case in settlements:
            attempts.clear()
            destination = output / case["name"]
            oracle = db.execute("select case when ?1 != 0 then ?1 when ?2 = 0 then 1 else 0 end",
                                (case["viewerExit"], case["viewerSignature"])).fetchone()[0]
            with patch("subprocess.run", side_effect=fleet):
                assert GATE["run"]("windows", destination, selected) == case["controllerExit"] == oracle
            assert attempts == case["attempts"], case["name"]
            assert int((destination / "viewer-1.status").read_text()) == oracle
            mesh = (destination / "mesh-1.log").read_text(encoding="utf-8")
            assert GATE["native_verdict"](mesh, GATE["SUITES"]["mesh"], selected["mesh"])["nativeSource"]["source"] == identities["mesh"]
            if oracle == 0:
                assert {k: v["nativeSource"]["source"] for k, v in GATE["verify"](destination, selected).items()} == identities
        partial_status = "Section workers is incomplete: The reader did not answer within 5 s"
        replies = iter((partial_status, ""))
        def interrupted_fleet(command, **options):
            if command[:3] == ["repo", "fleet", "status"]:
                diagnostic = next(replies, None)
                if diagnostic is not None:
                    return SimpleNamespace(stdout='{"sections":{"workers":{"rows":[]}}}', stderr=diagnostic)
            return fleet(command, **options)
        case = settlements[0]
        attempts.clear()
        progress = StringIO()
        with patch("subprocess.run", side_effect=interrupted_fleet), patch("time.sleep") as wait, redirect_stdout(progress):
            assert GATE["run"]("windows", output / "incomplete-workers", selected) == case["controllerExit"]
        assert attempts == case["attempts"] and len(wait.call_args_list) == 2
        lines = progress.getvalue().splitlines()
        assert lines[0] == "windows viewer readiness unavailable: " + partial_status, lines
        assert lines[1] == "windows viewer waiting for workspace-ready worker", lines
    print("Native behavior and held-source verdicts matched seven SQLite vectors each. Scoped dispatch passed both routes.")


if __name__ == "__main__":
    main()
