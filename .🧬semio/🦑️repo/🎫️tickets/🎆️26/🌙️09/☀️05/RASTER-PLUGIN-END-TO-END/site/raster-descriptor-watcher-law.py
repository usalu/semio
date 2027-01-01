"""🕰️ Exercises the actual Raster publication watcher's descriptor lifetime with an independent fixture."""
import json
from pathlib import Path
import runpy
import subprocess
import sys
import time
from unittest.mock import patch

site = Path(__file__).parent
generated = site.parent / "🗑️generated"
fixture = json.loads((site / "raster-descriptor-watcher.fixture.json").read_text())

class ProofRequested(Exception):
    """🔏️ Stops the watcher at its first real proof command."""

def event(command, stage):
    return "[script] " + json.dumps({"owner": "workspace-root", "command": command, "stage": stage}) + "\n"

def expect_proof(command, *, check):
    assert check and str(command[-1]) == "--model-only"
    raise ProofRequested

for case in fixture["cases"]:
    now = [0]
    def monotonic():
        now[0] += case["stepSeconds"]
        return now[0]

    path = generated / f"raster-watcher-{case['id']}.log"
    records = [event("components:describe", "running")] * case["heartbeatCount"]
    if case["described"]:
        records.append(event("components:describe", "complete"))
    if case["terminal"] == "cancelled":
        records.append("Cancelled (SIGINT); leases released.\n")
    elif case["terminal"] is not None:
        records.append(event("dev", case["terminal"]))
    path.write_text("".join(records))
    watcher = site / "prepare-raster-browser-proof.py"
    args = [str(watcher), str(path), str(generated), str(generated), "1" * 64, "watcher-law"]
    with patch.object(sys, "argv", args), patch.object(time, "monotonic", monotonic), patch.object(time, "sleep"), patch.object(subprocess, "run", expect_proof):
        try:
            runpy.run_path(str(watcher))
        except ProofRequested:
            actual = "proof"
        except SystemExit as error:
            actual = "failed" if "failed" in str(error) else "inactive"
        else:
            raise AssertionError("The watcher returned without a proof request or a descriptor verdict")
    assert actual == case["expected"], (case["id"], actual)
    if case["id"] == "heartbeat-past-original-deadline":
        assert now[0] > 4 * 60 * 60
    print(case["id"], actual)

class InventoryRequested(Exception):
    """🧮 Stops the finisher before its first validation command."""


def expect_inventory(command, *, check, env):
    assert check and env is None and "--check=" in str(command[-1])
    raise InventoryRequested


finisher = site / "finish-verified-c07-pages.py"
candidate = generated.resolve()
announcement = f"Local site raster: {candidate}\n"
complete = event("dev", "complete")
verified = f"Verified private Raster browser distribution {candidate}\n"
for case in fixture["finisherCases"]:
    path = generated / f"raster-finish-{case['id']}.log"
    records = {"announcement": announcement, "complete": complete, "verified": verified,
               "other": f"Verified private Raster browser distribution {candidate / 'other'}\n",
               "failed": event("dev", "failed") + "Run proof ended with exit code 1: sample\n"}
    records["retryCrash"] = "Bun v1.4.2 (test)\nRun child ended with exit code 1: sample\n"
    path.write_text("Run proof: output and log are retained\n" + "".join(records[name] for name in case["records"]), encoding="utf-8")
    args = [str(finisher), str(path), str(generated / "stamp.json"), str(generated), str(generated),
            str(generated), "1" * 64, "2" * 64]
    times = iter((0, 0, 0, 1801))
    with patch.object(sys, "argv", args), patch.object(time, "monotonic", lambda: next(times)), patch.object(time, "sleep"), patch.object(subprocess, "run", expect_inventory):
        try:
            runpy.run_path(str(finisher))
        except InventoryRequested:
            actual = "admitted"
        except SystemExit as error:
            actual = "failed" if "failed" in str(error) else "inactive"
        else:
            raise AssertionError("The finisher returned without a verification verdict")
    assert actual == case["expected"], (case["id"], actual)
    print(case["id"], actual)


class FrozenSiteChecked(Exception):
    """🧊️ Stops before the release candidate is read."""


def check_frozen_source(command, *, check):
    assert check
    if str(command[-1]).startswith("--check="):
        assert str(command[-2]) == "--frozen"
        raise FrozenSiteChecked


cut = "1" * 64
descriptor = generated / "raster-proof-owner-completed.log"
descriptor.write_text(event("components:describe", "complete") + event("dev", "complete"), encoding="utf-8")
for case in fixture["completedSiteCases"]:
    path = generated / f"raster-bound-{case['id']}.log"
    records = {"source": f"Frozen browser frontend compiled from {cut}\n", "foreign": f"Frozen browser frontend compiled from {'2' * 64}\n",
               "announce": announcement, "complete": complete, "retry": event("dev", "loading")}
    path.write_text("".join(records[name] for name in case["steps"]), encoding="utf-8")
    args = [str(watcher), str(descriptor), str(generated), str(generated), cut, "source-law", str(path)]
    if case.get("split"):
        frontend = generated / "paired-frontend"
        frontend.mkdir(exist_ok=True)
        other_cut = "2" * 64
        (frontend / ".snapshot.json").write_text(json.dumps({"digest": other_cut}))
        args.extend([f"--frontend-root={frontend}", f"--frontend-digest={other_cut}"])
    with patch.object(sys, "argv", args), patch.object(subprocess, "run", check_frozen_source):
        try:
            runpy.run_path(str(watcher))
        except FrozenSiteChecked:
            actual = "verified"
        except SystemExit as error:
            assert "exact frozen frontend" in str(error)
            actual = "refused"
        else:
            raise AssertionError("The completed site provided no source verdict")
    assert actual == case["expected"], (case["id"], actual)
    print(case["id"], actual)
