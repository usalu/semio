"""🤝 Run the Process two-peer journeys (edit with undo, cross-undo, concurrent edits, reconnect) in English and German against one Hub."""

import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import signal
import subprocess

TICKET = Path(__file__).resolve().parent
_SPEC = importlib.util.spec_from_file_location("process_two_client", TICKET / "run-process-two-client-edit.py")
BASE = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(BASE)
ROOT = BASE.ROOT
SCENARIO = json.loads((TICKET / "process-two-peer.json").read_text(encoding="utf-8"))
LOCALES = [row["id"] for row in SCENARIO["locales"]]
JOURNEYS = {row["id"]: row for row in SCENARIO["journeys"]}
WITNESSES = {name: ROOT / path for name, path in SCENARIO["witnesses"].items()}
STAGE_STEP = re.compile(r"step-[a-z0-9-]+")


def plan(hub, serve, output, capability, *, journeys, locales):
    """Every (journey, locale) pair with its own tag, report folder and verifier command."""
    rows = []
    for journey in journeys:
        witness = JOURNEYS[journey]["witness"]
        for locale in locales:
            tag = f"{journey}-{locale}"
            _, verify = BASE.commands(hub, serve, tag, output, capability, journey=journey, locale=locale,
                                      witness=None if witness is None else WITNESSES[witness])
            rows.append((journey, locale, tag, verify))
    return rows


def timeline(steps):
    ids = [step["id"] for step in steps]
    if ([step["index"] for step in steps] != list(range(len(steps))) or len(set(ids)) != len(ids)
            or any(step["kind"] != "Cut" or not STAGE_STEP.fullmatch(step["id"]) for step in steps)):
        raise ValueError("The typed Process timeline is malformed")
    return ids


def verify_concurrent_report(report, hub, serve, tag, locale="en"):
    required = JOURNEYS["concurrent"]["required"]
    row = BASE.verified_row(report, hub, serve, tag, "concurrent", required, locale)
    checks = row["checks"]
    document = row["artifactId"]
    start, both, converged, committed = (checks[name]["detail"] for name in required[4:])
    if start["artifactId"] != document or start["locale"] != locale:
        raise ValueError("The start check concerns another document or locale")
    if both["artifactId"] != document or both["verb"] != "addStep" or both["windowMs"] != SCENARIO["concurrentWindowMs"]:
        raise ValueError("The concurrent edit check concerns another document, command or window")
    if type(both["submittedGapMs"]) is not int or not 0 <= both["submittedGapMs"] <= both["windowMs"]:
        raise ValueError("The two authors did not submit within one concurrency window")
    if converged["artifactId"] != document or converged["locale"] != locale or converged["before"] != []:
        raise ValueError("The convergence check concerns another document, locale or starting timeline")
    a, b = timeline(converged["a"]), timeline(converged["b"])
    if a != b or len(a) != 2:
        raise ValueError("The peers did not converge on the same two concurrent steps")
    head0, head1 = committed["hubHead"]
    if (committed["artifactId"] != document or not all(type(head) is int for head in (head0, head1))
            or not 0 <= head0 or head1 < head0 + 2):
        raise ValueError("The Hub frontier did not advance by both concurrent edits")
    return {"spaceId": report["spaceId"], "artifactId": document, "frontiers": [head0, head1], "steps": a}


def verify_plain_report(report, hub, serve, tag, journey, locale="en"):
    return {"artifactId": BASE.verified_row(report, hub, serve, tag, journey, JOURNEYS[journey]["required"], locale)["artifactId"]}


def verifier(journey):
    return {
        "edit": lambda report, hub, serve, tag, locale: BASE.verify_report(report, hub, serve, tag, locale),
        "reconnect": lambda report, hub, serve, tag, locale: BASE.verify_reconnect_report(report, hub, serve, tag, locale),
        "concurrent": verify_concurrent_report,
        "cross-undo": lambda report, hub, serve, tag, locale: verify_plain_report(report, hub, serve, tag, "cross-undo", locale),
    }[journey]


def cancel(_signal, _frame):
    raise KeyboardInterrupt


def selection(value, universe, what):
    chosen = [part for part in value.split(",") if part] if value else list(universe)
    if not chosen or len(chosen) != len(set(chosen)) or any(part not in universe for part in chosen):
        raise ValueError(f"unknown or duplicate {what}: {value}")
    return chosen


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", default=f"process-two-peer-{os.getpid()}")
    parser.add_argument("--journeys", default="")
    parser.add_argument("--locales", default="")
    parser.add_argument("--hub")
    parser.add_argument("--serve")
    parser.add_argument("--admin-capability")
    parser.add_argument("--hub-budget-seconds", type=int, default=21600)
    parser.add_argument("--hub-memory-megabytes", type=int)
    parser.add_argument("--browser-budget-seconds", type=int, default=10800)
    parser.add_argument("--preflight-only", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]*", args.tag) or min(args.hub_budget_seconds, args.browser_budget_seconds) <= 0:
        parser.error("Use a portable run tag and positive phase budgets")
    external = (args.hub, args.serve, args.admin_capability)
    if any(external) and not all(external):
        parser.error("--hub, --serve and --admin-capability select an already served Hub together")
    journeys = selection(args.journeys, JOURNEYS, "journey")
    locales = selection(args.locales, LOCALES, "locale")
    hub, serve = (args.hub, args.serve) if args.hub else BASE.endpoints()
    generated = TICKET / "🗑️generated"
    capability = Path(args.admin_capability) if args.admin_capability else Path("<owner capability>")
    provision, _ = BASE.commands(hub, serve, "x", generated, capability)
    runs = plan(hub, serve, generated / args.tag, capability, journeys=journeys, locales=locales)
    if args.preflight_only:
        for witness in WITNESSES.values():
            if not witness.is_file():
                raise FileNotFoundError(witness)
        if not (ROOT / provision[1]).is_file():
            raise FileNotFoundError(ROOT / provision[1])
        print(json.dumps({"hub": None if args.hub else BASE.hub_command(provision, args.hub_memory_megabytes),
                          "browsers": [row[3] for row in runs]}, ensure_ascii=False))
        return
    signal.signal(signal.SIGTERM, cancel)
    run = generated / args.tag
    run.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_TWO_HUMAN_USER")}
    env["SEMIO_LANGUAGE"] = "en"
    phase, status, receipts = "hub", 1, []
    owner = None
    try:
        if args.hub:
            capability = Path(args.admin_capability)
        else:
            hub_log = run / "hub-owner.log"
            owner = subprocess.Popen(BASE.hub_command(provision, args.hub_memory_megabytes), cwd=ROOT,
                                     stdout=hub_log.open("wb"), stderr=subprocess.STDOUT, env=env)
            capability = BASE.wait_for_capability(owner, hub_log, hub, args.hub_budget_seconds)
        phase = "catalog"
        publication = None if args.hub else BASE.trusted_publication(capability)
        runs = plan(hub, serve, generated / args.tag, capability, journeys=journeys, locales=locales)
        for journey, locale, tag, command in runs:
            phase = f"browser:{tag}"
            with (run / f"{tag}-browser-owner.log").open("wb") as log:
                subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, check=True,
                               timeout=args.browser_budget_seconds)
            if owner is not None and owner.poll() is not None:
                raise RuntimeError(f"Local Hub owner exited {owner.returncode} during {tag}")
            phase = f"receipt:{tag}"
            if publication is not None and BASE.trusted_publication(capability) != publication:
                raise ValueError("The Hub changed its Process publication during the run")
            receipt = verifier(journey)(json.loads((generated / args.tag / tag / "report.json").read_text(encoding="utf-8")),
                                        hub, serve, tag, locale)
            receipts.append({"journey": journey, "locale": locale, "tag": tag, **receipt})
        phase, status = "complete", 0
    finally:
        if owner is not None and owner.poll() is None:
            owner.terminate()
            try:
                owner.wait(timeout=45)
            except subprocess.TimeoutExpired:
                owner.kill()
                owner.wait()
        (run / "status.json").write_text(json.dumps({"phase": phase, "status": status, "receipts": receipts}, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
