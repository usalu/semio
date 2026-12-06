#!/usr/bin/env python3
"""🦊️ Run Process Viewer Copy size acceptance against an identified publication."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
COUNTS = (200, 250)


def verify_report(report_path, scenario_path, fixture_receipt, preload_digest, tag, identities):
    report = json.loads(report_path.read_text(encoding="utf-8"))
    run = report["run"]
    scenario = scenario_path.read_bytes().rstrip(b"\n")
    expected = [step["name"] for step in json.loads(scenario)]
    observed = [step["name"] for step in report["stepResults"]]
    if (run["scenario"] != scenario_path.relative_to(TICKET).as_posix() or run["tag"] != tag
            or run["scenarioSha256"] != hashlib.sha256(scenario).hexdigest()
            or run["fixtureReceiptSha256"] != hashlib.sha256(fixture_receipt.read_bytes()).hexdigest()
            or run["preloadSha256"] != preload_digest
            or observed != expected or run["expectedSteps"] != len(expected) or run["ranSteps"] != len(expected)
            or run["passed"] is not True or run["failures"] or report["consoleErrors"]):
        raise ValueError(f"{tag}: Firefox did not pass the exact staged scenario")
    for key, identity in identities.items():
        receipt = run[key]
        if f"{receipt['wasmSha256']} {receipt['provenanceSha256']}" != identity:
            raise ValueError(f"{tag}: {key} differs from the intended publication")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--preflight-only", action="store_true")
    parser.add_argument("--expect-cancel", action="store_true")
    args = parser.parse_args()
    tag = os.environ.get("V", f"viewer-copy-size-{os.getpid()}")
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", tag):
        parser.error("Invalid run tag")
    run = GENERATED / tag
    run.mkdir()
    stage = run / "fixtures"
    env = os.environ | {"SEMIO_LANGUAGE": "en", "BROWSER_FIXTURE_DIRECTORY": str(stage)}
    scenarios = [GENERATED / f"{tag}-viewer-copy-{count}.json" for count in COUNTS]
    phase = "preflight"
    status = 1
    try:
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--",
                        str(TICKET / "prepare-viewer-copy-size-case.ts"), str(args.source.resolve()), str(GENERATED), tag,
                        *(["--expect-cancel"] if args.expect_cancel else [])],
                       cwd=ROOT, env=env, check=True)
        subprocess.run(["repo", "tools", "exec", "--light", "node", "--", str(TICKET / "validate-process-scenarios.mjs"),
                        f"--stage={stage}", f"--fixture-source={args.source.resolve()}", *map(str, scenarios)],
                       cwd=ROOT, env=env, check=True)
        if args.preflight_only:
            phase, status = "preflight-complete", 0
            return
        phase = "publication"
        identities = {"hubReceipt": env.get("EXPECTED_PROCESS_IDENTITY", ""),
                      "roboticReceipt": env.get("EXPECTED_ROBOTIC_IDENTITY", "")}
        if not all(re.fullmatch(r"[0-9a-f]{64} [0-9a-f]{64}", identity) for identity in identities.values()):
            raise ValueError("Set the expected Process and Robotic wasm and provenance SHA-256 pairs")
        bun = env.get("BUN_BINARY") or subprocess.check_output(
            ["repo", "tools", "exec", "--light", "bun", "--", "-p", "process.execPath"], cwd=ROOT, env=env, text=True).strip()
        receipts = ROOT / ".cache/b/p/m/browser/prototype/modules"
        env |= {"HUB_RECEIPT": str(receipts / "🏭️process/🧾️receipt.json"),
                "ROBOTIC_RECEIPT": str(receipts / "🤖️process-extension-robotic/🧾️receipt.json"),
                "PRELOAD": (TICKET / "actions-preload.js").read_text(encoding="utf-8"),
                "FF_PREFS": (TICKET / "light-prefs.js").read_text(encoding="utf-8")}
        preload_digest = hashlib.sha256(env["PRELOAD"].encode("utf-8")).hexdigest()
        for count, scenario in zip(COUNTS, scenarios, strict=True):
            phase = f"browser-{count}"
            case_tag = f"{tag}-{count}"
            with (GENERATED / f"{case_tag}.claim").open("x", encoding="utf-8") as claim:
                claim.write(f"{os.getpid()}\n")
            case_env = env | {"TAG": case_tag, "SCENARIO": scenario.relative_to(TICKET).as_posix(),
                              "BIDI_PORT": env.get("BIDI_PORT", "9576"), "LIVE_LOG": str(run / f"{count}-live.log")}
            with (run / f"{count}.log").open("xb") as log:
                subprocess.run(["repo", "capacity", "run", "--memory=2600", "--cpu=1", "--", bun,
                                str(TICKET / "verify-process-firefox-bidi.ts")], cwd=ROOT, env=case_env,
                               stdout=log, stderr=subprocess.STDOUT, check=True)
            verify_report(GENERATED / f"{case_tag}-report.json", scenario, stage / "receipt.json", preload_digest, case_tag, identities)
        phase, status = "complete", 0
    finally:
        (run / "status").write_text(f"{phase} status={status}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
