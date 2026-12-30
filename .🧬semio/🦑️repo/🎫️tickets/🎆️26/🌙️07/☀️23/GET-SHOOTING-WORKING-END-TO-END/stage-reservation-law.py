"""🧪️ Verify that a Pages refresh owns one bundler reservation."""

import argparse
import json
from pathlib import Path
import runpy
import shlex
import sys
import tempfile
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "🧰️framework").is_dir())
SIBLING = next((WORKSPACE / ".🧬semio").glob("*/🎫️tickets/*/*/*/SHOOTING-PLUGIN-END-TO-END"))
STAGE = runpy.run_path(str(TICKET / "stage-startup-update.py"))["main"]
REFRESH = SIBLING / "site-refresh.sh"


class BundlerBoundary(Exception):
    pass


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    generated = TICKET / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=generated) as scratch:
        scratch = Path(scratch)
        baseline = scratch / "baseline.json"
        baseline.write_text(json.dumps({"version": 1, "files": []}))
        destination = scratch / "dest"
        destination.mkdir()
        raw = scratch / "raw"
        source = REFRESH.relative_to(WORKSPACE)
        digest = STAGE.__globals__["sha"]
        argv = [
            "stage-startup-update.py", "--sibling", str(SIBLING), "--baseline", str(baseline),
            "--baseline-sha256", digest(baseline), "--destination", str(destination), "--raw", str(raw),
            "--candidate", str(scratch / "stage"), "--core", str(scratch / "core.wasm"),
            "--source", str(source), digest(source),
        ]
        def record(command, **kwargs):
            if REFRESH in command:
                assert command == ["sh", SIBLING / "site-refresh.sh", source]
                assert kwargs["env"]["SITE_TEST"] == str(raw)
                raise BundlerBoundary

        with patch.object(sys, "argv", argv), patch.dict(STAGE.__globals__, run=record, protect=lambda _: None):
            try:
                STAGE()
            except BundlerBoundary:
                pass
            else:
                raise AssertionError("Stage did not invoke the canonical refresh")
        release = runpy.run_path(str(TICKET / "release-after-native.py"))
        status = scratch / "run.json"
        for state, exit_code in [("finished", 0), ("failed", 1), ("cancelled", 130)]:
            record = {"state": state, "exitCode": exit_code}
            status.write_text(json.dumps(record))
            assert release["wait_for_run"](status) == record
            try:
                release["wait_for_native"](status)
            except RuntimeError as fault:
                assert exit_code and state in str(fault)
            else:
                assert exit_code == 0
        pin = runpy.run_path(str(TICKET / "install-accepted-pages.py"))["staged_receipt_sha256"]
        log = scratch / "output.log"
        status.write_text(json.dumps({"state": "finished", "exitCode": 0}))
        digest = "4" * 64
        proof = f"Verified staged startup update: {digest}\n"
        for sample, expected in [(proof, digest), ("verified\n", None), (proof + proof, None)]:
            log.write_text(sample)
            try:
                observed = pin(status)
            except ValueError:
                assert expected is None
            else:
                assert observed == expected
    prefix = ["repo", "--language=en", "capacity", "run", "--memory=1500", "--cpu=4", "--"]
    owned = [tokens for line in REFRESH.read_text().splitlines() if (tokens := shlex.split(line))[:len(prefix)] == prefix]
    assert len(owned) == 1 and any(token.endswith("site-settle.py") for token in owned[0])
    print("The refresh has one bundler reservation; only successful producers with one receipt authorize artifact acceptance")


if __name__ == "__main__":
    main()
