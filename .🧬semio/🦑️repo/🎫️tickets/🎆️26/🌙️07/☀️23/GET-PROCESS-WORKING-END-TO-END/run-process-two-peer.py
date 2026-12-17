"""🤝 Run the Process two-peer journeys (edit with undo, cross-undo, concurrent edits, reconnect) in English and German against one Hub."""

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import secrets
import signal
import subprocess

TICKET = Path(__file__).resolve().parent
_SPEC = importlib.util.spec_from_file_location("process_two_client", TICKET / "run-process-two-client-edit.py")
BASE = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(BASE)
ROOT = BASE.ROOT
_CONFORMANCE_SPEC = importlib.util.spec_from_file_location("process_conformance", ROOT / "✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/conformance.py")
CONFORMANCE = importlib.util.module_from_spec(_CONFORMANCE_SPEC)
_CONFORMANCE_SPEC.loader.exec_module(CONFORMANCE)
REPO_DOOR = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts"
SCENARIO = json.loads((TICKET / "process-two-peer.json").read_text(encoding="utf-8"))
LOCALES = [row["id"] for row in SCENARIO["locales"]]
JOURNEYS = {row["id"]: row for row in SCENARIO["journeys"]}
WITNESSES = {name: ROOT / path for name, path in SCENARIO["witnesses"].items()}
STAGE_STEP = re.compile(r"step-[a-z0-9-]+")


def repo_command(command, runtime):
    """🚪 Run the normal Repo entry or its registered Bun source door."""
    if runtime is None:
        return command
    door = [runtime, str(REPO_DOOR), *command[:1]]
    if command[1:3] == ["capacity", "run"]:
        boundary = command.index("--") + 1
        return [*door, *command[1:boundary], *repo_command(command[boundary:], runtime)]
    if command[1] == "./📜️script.ts":
        return [runtime, *command[1:]]
    return [*door, *command[1:]]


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
    before = timeline(start["before"])
    if len(before) != 1 or start["pieces"] != [f"{before[0]}#0", f"{before[0]}#1"] or start["treeA"] != start["treeB"]:
        raise ValueError("The peers did not share the same split baseline")
    pieces = start["pieces"]
    edges = start["treeA"]
    if len({edge["id"] for edge in edges}) != len(edges) or len([edge for edge in edges if edge["parent"] is None]) != 1 or len([edge for edge in edges if edge["id"] == before[0] and edge["parent"] is not None]) != 1:
        raise ValueError("The baseline tree identities or root are invalid")
    if any({"id": piece, "parent": before[0]} not in start["treeA"] for piece in pieces):
        raise ValueError("The split outputs are absent from the baseline tree")
    if both["artifactId"] != document or both["verb"] != "addStep" or both["windowMs"] != SCENARIO["concurrentWindowMs"] or both["pieces"] != pieces:
        raise ValueError("The concurrent edit check concerns another document, command, window or pieces")
    if type(both["submittedGapMs"]) is not int or not 0 <= both["submittedGapMs"] <= both["windowMs"]:
        raise ValueError("The two authors did not submit within one concurrency window")
    if converged["artifactId"] != document or converged["locale"] != locale or converged["before"] != start["before"] or converged["pieces"] != pieces:
        raise ValueError("The convergence check concerns another document, locale or split baseline")
    a, b = timeline(converged["a"]), timeline(converged["b"])
    added = [id for id in a if id not in before]
    if a != b or len(a) != len(before) + 2 or not all(id in a for id in before) or len(added) != 2:
        raise ValueError("The peers did not converge on both concurrent steps")
    for key in ("treeA", "treeB"):
        edges = converged[key]
        if sorted(edge["parent"] for edge in edges if edge["id"] in added) != pieces:
            raise ValueError("The concurrent steps did not consume distinct split pieces")
    head0, head1 = committed["hubHead"]
    if (committed["artifactId"] != document or not all(type(head) is int for head in (head0, head1))
            or not 0 <= head0 or head1 < head0 + 2):
        raise ValueError("The Hub frontier did not advance by both concurrent edits")
    return {"spaceId": report["spaceId"], "artifactId": document, "frontiers": [head0, head1], "steps": a}


def verify_cross_undo_report(report, hub, serve, tag, locale="en"):
    row = BASE.verified_row(report, hub, serve, tag, "cross-undo", JOURNEYS["cross-undo"]["required"], locale)
    checks, document = row["checks"], row["artifactId"]
    details = lambda name: checks[name]["detail"]
    first, second = details("A edits → B sees"), details("B edits → A sees")
    seed, a, b = second["seed"], second["aId"], second["bId"]
    if len({seed, a, b}) != 3 or first["seed"] != seed or first["aId"] != a or first["verb"] != "addStep":
        raise ValueError("The two Process authors do not have distinct identities")
    pieces = [f"{seed}#0", f"{seed}#1"]
    if first["pieces"] != pieces or second["pieces"] != pieces:
        raise ValueError("The Process edits did not target both split outputs")
    stages = [(first, {seed, a}), (second, {seed, a, b}),
              (details("B's undo withdraws only B's edit"), {seed, a}),
              (details("B's next undo leaves A's edit alone"), {seed, a}),
              (details("B's redo restores only B's edit"), {seed, a, b}),
              (details("A's undo under B's later edit keeps B's edit"), {seed, b}),
              (details("A's redo restores A's edit under B's"), {seed, a, b}),
              (details("the hub refuses another actor's crafted undo of A's edit, and nothing changes"), {seed, a, b})]
    for index, (detail, expected) in enumerate(stages):
        if detail["artifactId"] != document or detail["seed"] != seed or detail["aId"] != a or index and detail["bId"] != b:
            raise ValueError("A cross-undo stage concerns another artifact or actor")
        if detail["a"] != detail["b"] or set(timeline(detail["a"])) != expected:
            raise ValueError("Cross-undo did not preserve the exact authored steps")
        for tree in (detail["treeA"], detail["treeB"]):
            if len({edge["id"] for edge in tree}) != len(tree) or not any(edge["id"] == seed and edge["parent"] is not None for edge in tree):
                raise ValueError("The split tree is malformed")
            if any({"id": piece, "parent": seed} not in tree for piece in pieces):
                raise ValueError("A split output is missing")
            if any({"id": id, "parent": pieces[0 if id == a else 1]} not in tree for id in (a, b) if id in expected):
                raise ValueError("An authored step has the wrong parent")
    for index, (detail, _) in enumerate(stages):
        before, after = detail["hubHead"]
        if not all(type(value) is int and value >= 0 for value in (before, after)) or (after <= before if index in (0, 1, 2, 4, 5, 6) else after < before):
            raise ValueError("Cross-undo Hub frontier did not advance correctly")
        if index and before != stages[index - 1][0]["hubHead"][1]:
            raise ValueError("Cross-undo Hub checkpoints do not join")
    forged = stages[-1][0]
    if (forged["hubHead"][0] != forged["hubHead"][1] or forged["hubAccepted"] is not False or forged["persisted"] is not False
            or "history.foreign-transition" not in forged["refusal"] or not forged["aOperations"]
            or any(not isinstance(value, str) or not value for value in forged["aOperations"])
            or any(forged[key] != stages[-2][0][key] for key in ("a", "b", "treeA", "treeB"))):
        raise ValueError("The Hub did not refuse the foreign actor's undo without change")
    return {"artifactId": document, "steps": {"seed": seed, "a": a, "b": b}}


def verifier(journey):
    return {
        "edit": lambda report, hub, serve, tag, locale: BASE.verify_report(report, hub, serve, tag, locale),
        "reconnect": lambda report, hub, serve, tag, locale: BASE.verify_reconnect_report(report, hub, serve, tag, locale),
        "concurrent": verify_concurrent_report,
        "cross-undo": verify_cross_undo_report,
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
    parser.add_argument("--source-cut")
    parser.add_argument("--capture-source-cut", action="store_true")
    parser.add_argument("--hub-budget-seconds", type=int, default=21600)
    parser.add_argument("--hub-memory-megabytes", type=int)
    parser.add_argument("--browser-budget-seconds", type=int, default=10800)
    parser.add_argument("--repo-bun", type=Path, help="Absolute path of the registered Bun runtime for the Repo source door")
    parser.add_argument("--preflight-only", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]*", args.tag) or min(args.hub_budget_seconds, args.browser_budget_seconds) <= 0:
        parser.error("Use a portable run tag and positive phase budgets")
    external = (args.hub, args.serve, args.admin_capability)
    if any(external) and not all(external):
        parser.error("--hub, --serve and --admin-capability select an already served Hub together")
    if args.source_cut is not None and not re.fullmatch(r"[a-f0-9]{64}", args.source_cut):
        parser.error("--source-cut requires a complete lowercase 64-character SHA-256 digest")
    if args.source_cut is not None and args.capture_source_cut:
        parser.error("--source-cut and --capture-source-cut are mutually exclusive")
    if (args.source_cut is not None or args.capture_source_cut) and any(external):
        parser.error("source-cut options require an owned Hub and cannot be combined with --hub, --serve or --admin-capability")
    if args.repo_bun is not None and (not args.repo_bun.is_absolute() or not args.repo_bun.is_file() or not REPO_DOOR.is_file()):
        parser.error("--repo-bun requires the absolute path of an installed Bun runtime and a Repo source door")
    runtime = str(args.repo_bun) if args.repo_bun is not None else None
    journeys = selection(args.journeys, JOURNEYS, "journey")
    locales = selection(args.locales, LOCALES, "locale")
    hub, serve = (args.hub.removesuffix("/"), BASE.joined_serve_url(args.serve)) if args.hub else BASE.endpoints()
    generated = TICKET / "🗑️generated"
    capability = Path(args.admin_capability) if args.admin_capability else Path("<owner capability>")
    provision, _ = BASE.commands(hub, serve, "x", generated, capability)
    owner_command = repo_command(BASE.hub_command(provision, args.hub_memory_megabytes,
                                 source_cut=args.source_cut, capture_source_cut=args.capture_source_cut), runtime)
    runs = plan(hub, serve, generated / args.tag, capability, journeys=journeys, locales=locales)
    if args.preflight_only:
        for witness in WITNESSES.values():
            if not witness.is_file():
                raise FileNotFoundError(witness)
        if not (ROOT / provision[1]).is_file():
            raise FileNotFoundError(ROOT / provision[1])
        print(json.dumps({"hub": None if args.hub else owner_command,
                          "browsers": [repo_command(row[3], runtime) for row in runs],
                          **({"expectedSourceCut": args.source_cut} if args.source_cut is not None else {}),
                          **({"captureSourceCut": True} if args.capture_source_cut else {})}, ensure_ascii=False))
        return
    signal.signal(signal.SIGTERM, cancel)
    run = generated / args.tag
    run.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_TWO_HUMAN_USER")}
    env["SEMIO_LANGUAGE"] = "en"
    if runtime is not None:
        env["BUN_RUNTIME_TRANSPILER_CACHE_PATH"] = "0"
    phase, status, receipts = "hub", 1, []
    case_evidence, local_evidence = [], None
    owner = None
    retained = {}
    observed_cut = args.source_cut
    try:
        if args.hub:
            capability = Path(args.admin_capability)
        else:
            hub_log = run / "hub-owner.log"
            with hub_log.open("wb") as stream:
                owner = BASE.spawn_repo_child(owner_command, stream, env)
            capability = BASE.wait_for_capability(owner, hub_log, hub, args.hub_budget_seconds, expected_source_cut=args.source_cut,
                                                  require_retained=args.capture_source_cut, retained_out=retained)
            if args.capture_source_cut:
                observed_cut = retained["sourceDigest"]
        phase = "catalog"
        publication = None if args.hub else BASE.trusted_publication(capability, expected_source_cut=observed_cut)
        if retained and publication["pointer"]["profileId"] != retained["catalogProfileId"]:
            raise ValueError("The Hub publication profile changed after retained readiness")
        runs = plan(hub, serve, generated / args.tag, capability, journeys=journeys, locales=locales)
        for journey, locale, tag, command in runs:
            phase = f"browser:{tag}"
            with (run / f"{tag}-browser-owner.log").open("wb") as log:
                BASE.run_repo_child(repo_command(command, runtime), log, env, args.browser_budget_seconds)
            if owner is not None and owner.poll() is not None:
                raise RuntimeError(f"Local Hub owner exited {owner.returncode} during {tag}")
            phase = f"receipt:{tag}"
            if publication is not None and BASE.trusted_publication(capability, expected_source_cut=observed_cut) != publication:
                raise ValueError("The Hub changed its Process publication during the run")
            report_bytes = (generated / args.tag / tag / "report.json").read_bytes()
            receipt = verifier(journey)(json.loads(report_bytes), hub, serve, tag, locale)
            case_evidence.append({"journey": journey, "locale": locale, "reportSha256": hashlib.sha256(report_bytes).hexdigest()})
            verified = {"journey": journey, "locale": locale, "tag": tag, **receipt,
                             **({"publication": publication} if publication is not None else {}),
                             **({"sourceCutDigest": observed_cut, "retainedSession": retained} if args.capture_source_cut else {}),
                             **({"expectedSourceCut": args.source_cut} if args.source_cut is not None else {})}
            receipts.append(verified)
            (generated / args.tag / tag / "verified.json").write_text(json.dumps(verified, ensure_ascii=False) + "\n", encoding="utf-8")
        if retained and len(case_evidence) == 8:
            phase = "conformance-evidence"
            if owner is None or owner.poll() is not None:
                raise RuntimeError("The Hub owner exited before conformance evidence was assembled")
            if BASE.trusted_publication(capability, expected_source_cut=observed_cut) != publication:
                raise ValueError("The Hub changed its Process publication before conformance evidence was assembled")
            evidence = CONFORMANCE.assemble_local_process_conformance(retained, publication, case_evidence, secrets.token_hex(16), "local")
            local_evidence = {"authentication": "none-local", "evidence": evidence}
        phase, status = "complete", 0
    finally:
        try:
            BASE.stop_repo_child(owner)
        except (OSError, RuntimeError, subprocess.TimeoutExpired, KeyboardInterrupt):
            phase, status, local_evidence = "cleanup", 1, None
            raise
        finally:
            (run / "status.json").write_text(json.dumps({"phase": phase, "status": status, "receipts": receipts,
                                     **({"localConformanceEvidence": local_evidence} if local_evidence is not None else {}),
                                     **({"expectedSourceCut": args.source_cut} if args.source_cut is not None else {}),
                                     **({"sourceCutDigest": observed_cut, "retainedSession": retained} if args.capture_source_cut and observed_cut is not None else {})}, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
