#!/usr/bin/env python3
"""🧾️ Checks that size acceptance rejects changed fixture and ordered step evidence."""

import copy
import hashlib
import json
from pathlib import Path
import runpy
import tempfile

TICKET = Path(__file__).resolve().parent
verify_report = runpy.run_path(str(TICKET / "run-viewer-copy-size-acceptance.py"))["verify_report"]

with tempfile.TemporaryDirectory(prefix="copy-size-receipt-", dir=TICKET / "🗑️generated") as scratch:
    scratch = Path(scratch)
    scenario = scratch / "two-steps.json"
    receipt = scratch / "fixture-receipt.json"
    report = scratch / "report.json"
    scenario.write_text('[{"name":"mounted Copy"},{"name":"verifies bytes"}]\n', encoding="utf-8")
    receipt.write_text('{"fixtures":{"timeline.semio-archive":"example"}}\n', encoding="utf-8")
    digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    identities = {"hubReceipt": "a b", "roboticReceipt": "c d"}
    preload_digest = hashlib.sha256(b"() => {}\n").hexdigest()
    evidence = {"run": {
        "tag": "mounted", "scenario": scenario.relative_to(TICKET).as_posix(),
        "scenarioSha256": hashlib.sha256(scenario.read_bytes().rstrip(b"\n")).hexdigest(),
        "fixtureReceiptSha256": digest(receipt), "preloadSha256": preload_digest,
        "expectedSteps": 2, "ranSteps": 2,
        "passed": True, "failures": [], "hubReceipt": {"wasmSha256":"a","provenanceSha256":"b"},
        "roboticReceipt": {"wasmSha256":"c","provenanceSha256":"d"}},
        "stepResults": [{"name":"mounted Copy"},{"name":"verifies bytes"}], "consoleErrors": []}

    report.write_text(json.dumps(evidence), encoding="utf-8")
    verify_report(report, scenario, receipt, preload_digest, "mounted", identities)
    for key in ("fixture", "preload", "order", "identity", "console"):
        changed = copy.deepcopy(evidence)
        if key == "fixture": changed["run"]["fixtureReceiptSha256"] = "foreign"
        if key == "preload": changed["run"]["preloadSha256"] = "foreign"
        if key == "order": changed["stepResults"].reverse()
        if key == "identity": changed["run"]["hubReceipt"]["provenanceSha256"] = "other"
        if key == "console": changed["consoleErrors"] = [{"text": "runtime error"}]
        report.write_text(json.dumps(changed), encoding="utf-8")
        try:
            verify_report(report, scenario, receipt, preload_digest, "mounted", identities)
        except ValueError:
            continue
        raise AssertionError(f"Accepted changed {key} evidence")
print("Viewer Copy mounted receipt accepted exact evidence and refused five changed receipts")
