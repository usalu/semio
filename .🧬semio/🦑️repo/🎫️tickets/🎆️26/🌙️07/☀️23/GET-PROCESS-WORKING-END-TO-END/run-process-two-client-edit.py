"""👥 Run installed Process collaboration with an isolated development Hub."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
DEV = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"
KIND = "3d.process"
WITNESS = ROOT / "✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts"
STAGES = ("initial", "after-a", "after-b", "after-a-undo", "after-b-undo", "after-b-redo", "reload")
REQUIRED = (
    "A creates + opens", "B opens via Space index", "presence 2/2",
    "A edits → B sees", "B edits → A sees", "A undoes own (B's stays)",
    "B undoes own (both back to the start)", "B redoes own (both see it again)",
    "reload converges", "every window accepts interaction", "Process Add Step state converges",
)

RECONNECT_STAGES = ("initial", "offline", "caught-up", "after-reconnect")
RECONNECT_REQUIRED = (
    "A creates + opens", "B opens via Space index", "presence 2/2", "every window accepts interaction",
    "A responsive during outage", "B edits while A disconnected", "same artifact catches up",
    "A edits after reconnect", "Process Add Step reconnects",
)


def commands(hub, serve, tag, output, capability, *, journey="edit"):
    provision = ["repo", "./📜️script.ts", "dev", "hub", hub, "--packages", "stdio,gis,space,process"]
    verify = ["repo", "run", "@semio-tech/framework-os-dev:two-human", "--", "--hub", hub, "--serve", serve,
              "--journey", journey, "--locale", "en", "--kinds", KIND, "--tag", tag,
              "--out", str(output), "--admin-capability", str(capability),
              "--edit-witness-module", WITNESS.relative_to(ROOT).as_posix()]
    return provision, verify


def hub_command(provision, megabytes):
    if megabytes is None:
        return provision
    return ["repo", "capacity", "run", f"--memory={megabytes}", "--", *provision]


def plan(hub, serve, tag, output, capability, *, journey):
    if journey != "both":
        provision, verify = commands(hub, serve, tag, output, capability, journey=journey)
        return provision, [(journey, tag, output, verify)]
    provision, edit = commands(hub, serve, "edit", output / tag, capability)
    _, reconnect = commands(hub, serve, "reconnect", output / tag, capability, journey="reconnect")
    return provision, [("edit", "edit", output / tag, edit), ("reconnect", "reconnect", output / tag, reconnect)]


def verify_projection(steps, binding, space, document):
    for side in ("a", "b"):
        mounted = [row for row in binding[side]
                   if row["visible"] is True and row["space"] == space and row["document"] == document]
        if not mounted or any(row["role"] != "editor" or not row["instance"] or not row["window"] for row in mounted):
            raise ValueError(f"{side}: Process editor binding evidence is missing or invalid")
    if (any(step["kind"] != "Cut" or not step["id"] or type(step["index"]) is not int for step in steps)
            or [step["index"] for step in steps] != sorted({step["index"] for step in steps})):
        raise ValueError("The reported Process step projections are invalid")
    return [step["id"] for step in steps]


def verify_steps(stages, space, document):
    if [row["stage"] for row in stages] != list(STAGES):
        raise ValueError("The typed Process checkpoints are missing or out of order")
    observed = {}
    for row in stages:
        steps = row["a"]
        if row["spaceId"] != space or row["documentId"] != document or steps != row["b"]:
            raise ValueError("The typed Process peers disagree or opened another document")
        observed[row["stage"]] = verify_projection(steps, row["binding"], space, document)
    first = observed["after-a"]
    both = observed["after-b"]
    second = observed["after-a-undo"]
    if (observed["initial"] or observed["after-b-undo"] or len(first) != 1 or len(second) != 1
            or first == second or len(both) != 2 or set(both) != set(first + second)
            or observed["after-b-redo"] != second or observed["reload"] != second):
        raise ValueError("Process Add Step, actor undo, redo or reload changed the wrong step")
    return {"a": first[0], "b": second[0]}


def verified_row(report, hub, serve, tag, journey, required):
    if (report["tag"] != tag or report["hub"] != hub or report["serves"] != [serve, serve]
            or report["journey"] != journey or report["locale"] != "en-US"
            or report["kinds"] != [KIND] or not report["spaceId"]
            or report.get("fatal") or report.get("cancelled")):
        raise ValueError("The runner did not open the requested Process scope")
    row, = report["rows"]
    checks = row["checks"]
    if (row["kindId"] != KIND or row["plugin"] != "process" or not row["artifactId"]
            or row["pass"] is not True or row["faults"] != {"A": [], "B": []}
            or not set(required) <= checks.keys() or any(check["pass"] is not True for check in checks.values())):
        raise ValueError("The Process row is missing required collaboration evidence")
    return row


def verify_report(report, hub, serve, tag):
    row = verified_row(report, hub, serve, tag, "edit", REQUIRED)
    checks = row["checks"]
    a_edit = checks["A edits → B sees"]["detail"]
    b_edit = checks["B edits → A sees"]["detail"]
    undo = checks["A undoes own (B's stays)"]["detail"]
    reload = checks["reload converges"]["detail"]
    start, edited = a_edit["hubHead"]
    before_undo, after_undo = undo["hubHead"]
    reopened = reload["hubHead"]
    if (not all(type(head) is int for head in (start, edited, before_undo, after_undo, reopened))
            or not 0 <= start < edited <= before_undo < after_undo < reopened):
        raise ValueError("The mounted edits did not advance an authoritative Hub frontier")
    if (a_edit["verb"] != "addStep" or not a_edit["a"] or a_edit["a"] != a_edit["b"]
            or not b_edit["a"] or b_edit["a"] != b_edit["b"] or b_edit["a"] == a_edit["a"]
            or len(reload["settled"]) != 2 or not reload["settled"][0]
            or reload["settled"][0] != reload["settled"][1] or reload["settled"] != reload["afterReload"]):
        raise ValueError("The peers did not render and replay the Process edit")
    steps = verify_steps(checks["Process Add Step state converges"]["detail"]["stages"],
                         report["spaceId"], row["artifactId"])
    return {"spaceId": report["spaceId"], "artifactId": row["artifactId"],
            "frontiers": [start, edited, before_undo, after_undo, reopened], "steps": steps}


def verify_reconnect_report(report, hub, serve, tag):
    row = verified_row(report, hub, serve, tag, "reconnect", RECONNECT_REQUIRED)
    space, document = report["spaceId"], row["artifactId"]
    checks = row["checks"]
    responsive, offline_edit, catch_up, next_edit = (checks[name]["detail"] for name in RECONNECT_REQUIRED[4:8])
    if any(detail["artifactId"] != document for detail in (responsive, offline_edit, catch_up, next_edit)):
        raise ValueError("The transport checks concern another Process document")
    start, committed = offline_edit["hubHead"]
    resumed, continued = next_edit["hubHead"]
    frontiers = [start, committed, resumed, continued]
    if (offline_edit["verb"] != "addStep" or next_edit["verb"] != "addStep"
            or not all(type(head) is int for head in frontiers)
            or not 0 <= start < committed <= resumed < continued):
        raise ValueError("The Process edits did not advance the Hub before and after reconnect")
    stages = checks["Process Add Step reconnects"]["detail"]["stages"]
    if [stage["stage"] for stage in stages] != list(RECONNECT_STAGES):
        raise ValueError("The typed Process reconnect checkpoints are missing or out of order")
    for stage in stages:
        if stage["spaceId"] != space or stage["documentId"] != document:
            raise ValueError("The typed Process reconnect stages concern another document")
        for side in ("a", "b"):
            steps = stage[side]
            ids = verify_projection(steps, stage["binding"], space, document)
            if ([step["index"] for step in steps] != list(range(len(steps)))
                    or any(not re.fullmatch(r"step-[a-z0-9-]+", step_id) for step_id in ids)
                    or len(ids) != len(set(ids))):
                raise ValueError("The reconnect projection contains invalid Process step identities or indexes")
    base, offline, caught, after = stages
    b_edited = offline["b"]
    both = after["a"]
    if (base["a"] or base["b"] or offline["a"] or len(b_edited) != 1
            or caught["a"] != b_edited or caught["b"] != b_edited
            or after["b"] != both or len(both) != 2):
        raise ValueError("The disconnected Process editor did not replay the exact missed edit")
    b = b_edited[0]["id"]
    fresh = {step["id"] for step in both}
    if b not in fresh or len(fresh) != 2:
        raise ValueError("The resumed Process editor did not add a distinct step")
    return {"spaceId": space, "artifactId": document, "frontiers": frontiers,
            "steps": {"a": (fresh - {b}).pop(), "b": b}}


def trusted_publication(capability):
    catalog = capability.parent / "trusted-catalog"
    pointer = json.loads((catalog / "current.json").read_text(encoding="utf-8"))
    generation = pointer["generationId"]
    if not re.fullmatch(r"[a-f0-9]{64}", generation):
        raise ValueError("Invalid Hub catalog generation")
    bundle_bytes = (catalog / "generations" / generation / "trusted-catalog.json").read_bytes()
    if hashlib.sha256(bundle_bytes).hexdigest() != pointer["bundleSha256"]:
        raise ValueError("Hub catalog bundle differs from its published identity")
    bundle = json.loads(bundle_bytes)
    profile, = (row for row in bundle["profiles"] if row["id"] == pointer["profileId"] and row["generationId"] == generation)
    process, = (row for row in bundle["packages"] if row["pluginId"] == "process" and row["packageId"] == "semio:process")
    editor, = (row["target"] for row in profile["openTargets"] if row["package"]["pluginId"] == "process"
               and row["target"]["artifactKind"] == KIND and row["target"]["role"] == "editor")
    return {"generation": generation, "bundleSha256": pointer["bundleSha256"],
            "processComponentSha256": process["component"]["sha256"], "surfaceId": editor["surfaceId"]}


def endpoints():
    with socket.socket() as hub, socket.socket() as serve:
        for port in (hub, serve):
            port.bind(("127.0.0.1", 0))
        return tuple(f"http://127.0.0.1:{port.getsockname()[1]}" for port in (hub, serve))


def wait_for_capability(owner, log, hub, budget_seconds):
    ready = f"[dev-local-hub] ready at {hub}; admin capability in "
    deadline = time.monotonic() + budget_seconds
    with log.open(encoding="utf-8", errors="replace") as stream:
        while time.monotonic() < deadline:
            while True:
                position = stream.tell()
                line = stream.readline()
                if not line.endswith("\n"):
                    stream.seek(position)
                    break
                if line.startswith(ready):
                    capability = Path(line.removeprefix(ready).strip())
                    if capability.is_absolute() and capability.is_file():
                        return capability
            if owner.poll() is not None:
                raise RuntimeError(f"Local Hub owner exited {owner.returncode}. See {log}")
            time.sleep(1)
    raise TimeoutError(f"Local Hub did not publish readiness in {budget_seconds} seconds. See {log}")


def cancel(_signal, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", default=f"process-two-client-{os.getpid()}")
    parser.add_argument("--hub-budget-seconds", type=int, default=21600)
    parser.add_argument("--hub-memory-megabytes", type=int)
    parser.add_argument("--browser-budget-seconds", type=int, default=10800)
    parser.add_argument("--preflight-only", action="store_true")
    parser.add_argument("--journey", choices=("edit", "reconnect", "both"), default="edit")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]*", args.tag) or min(args.hub_budget_seconds, args.browser_budget_seconds) <= 0:
        parser.error("Use a portable run tag and positive phase budgets")
    if args.hub_memory_megabytes is not None and args.hub_memory_megabytes <= 0:
        parser.error("Use a positive Hub memory reservation")
    hub, serve = endpoints()
    generated = TICKET / "🗑️generated"
    provision, browsers = plan(hub, serve, args.tag, generated, Path("<owner capability>"), journey=args.journey)
    if args.preflight_only:
        if not (ROOT / provision[1]).is_file():
            raise FileNotFoundError(ROOT / provision[1])
        project = json.loads((DEV / "📋️project.json").read_text(encoding="utf-8"))
        verify = browsers[0][3]
        project_name, target = verify[2].rsplit(":", 1)
        if project["name"] != project_name or not project["targets"][target]["options"]["forwardAllArgs"]:
            raise ValueError(f"{verify[2]} is not an owned argument-forwarding target")
        if not WITNESS.is_file():
            raise FileNotFoundError(WITNESS)
        browser_plan = {"browser": verify} if len(browsers) == 1 else {"browsers": [row[3] for row in browsers]}
        print(json.dumps({"hub": hub_command(provision, args.hub_memory_megabytes), **browser_plan}, ensure_ascii=False))
        return
    if not WITNESS.is_file():
        raise FileNotFoundError(WITNESS)
    signal.signal(signal.SIGTERM, cancel)
    run = generated / args.tag
    run.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_TWO_HUMAN_USER")}
    env["SEMIO_LANGUAGE"] = "en"
    hub_log = run / "hub-owner.log"
    phase, status = "hub", 1
    try:
        with hub_log.open("wb") as stream, subprocess.Popen(
            hub_command(provision, args.hub_memory_megabytes), cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT, env=env
        ) as owner:
            try:
                capability = wait_for_capability(owner, hub_log, hub, args.hub_budget_seconds)
                phase = "catalog"
                publication = trusted_publication(capability)
                _, browsers = plan(hub, serve, args.tag, generated, capability, journey=args.journey)
                for journey, tag, output, verify in browsers:
                    phase = "browser" if len(browsers) == 1 else f"browser:{journey}"
                    log_name = "browser-owner.log" if len(browsers) == 1 else f"{journey}-browser-owner.log"
                    with (run / log_name).open("wb") as browser_log:
                        subprocess.run(verify, cwd=ROOT, env=env, stdout=browser_log,
                                       stderr=subprocess.STDOUT, check=True, timeout=args.browser_budget_seconds)
                    if owner.poll() is not None:
                        raise RuntimeError(f"Local Hub owner exited {owner.returncode} during the browser journey. See {hub_log}")
                    phase = "receipt" if len(browsers) == 1 else f"receipt:{journey}"
                    if trusted_publication(capability) != publication:
                        raise ValueError("The Hub changed its Process publication during the journey")
                    verify_receipt = verify_report if journey == "edit" else verify_reconnect_report
                    receipt = verify_receipt(json.loads((output / tag / "report.json").read_text(encoding="utf-8")),
                                             hub, serve, tag)
                    receipt["publication"] = publication
                    (output / tag / "verified.json").write_text(json.dumps(receipt) + "\n", encoding="utf-8")
                phase, status = "complete", 0
            finally:
                if owner.poll() is None:
                    owner.terminate()
                    try:
                        owner.wait(timeout=45)
                    except subprocess.TimeoutExpired:
                        owner.kill()
                        owner.wait()
    finally:
        (run / "status.json").write_text(json.dumps({"phase": phase, "status": status}) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
