"""🌐️ Retry the unsubmitted Linux CAD gates once shared CAS writes recover."""
import argparse
from datetime import datetime
import json
import os
from pathlib import Path
import re
import runpy
import signal
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUT = TICKET / "🗑️generated"
PREFLIGHT = runpy.run_path(str(TICKET / "run-cad-platform-when-ready.py"))
BROWSER = runpy.run_path(str(TICKET / "run-cad-browser-platform-when-ready.py"))
CANONICAL = runpy.run_path(str(TICKET / "smoke-canonical-cad.py"))
MANAGED = runpy.run_path(str(TICKET / "watch-cad-managed-after-warm.py"))
WORKER = "g1-m04"
ELIGIBILITY_POLL_SECONDS = 10
ORIGINS = Path("/Volumes/semio-store/v1/origins")
STATUS = [
    "repo", "tools", "exec", "--light", "bun", "--", "-e",
    'import {observeRemoteCacheStatusV1 as status} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/📊️status/📥️observation/🟦️.ts";'
    'const sampledAt=new Date().toISOString();const a=await status({root:process.cwd(),environment:process.env,'
    'signal:AbortSignal.timeout(18000),progress:()=>undefined,tools:async()=>[]});'
    'process.stdout.write(JSON.stringify({sampledAt,configured:a.configured,source:a.resolution?.endpointFrom,'
    'serverFault:a.serverFault,startedAt:a.server?.startedAt,readOnly:a.server?.readOnly,casCapacity:a.server?.casCapacity,sessionCAS:a.server?.session?.cas}));',
]


OPERATION_MEMORY_MB = 3072


def scheduler_worker_command(worker, platform):
    """🪪️ Query scheduler identity, headroom and the requested worker's replica cut."""
    return [*STATUS[:-1],
        'import {fleetWorkersV1 as workers} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";'
        'import {readRemoteExecutionFleetLoadV1 as load} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";'
        'import {remoteExecutionPlatformMatchesV1 as matches} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🟦️.ts";'
        'import {checkoutExecutionHostV1 as host,checkoutTestPlatformV1 as required,checkoutTestCoversV1 as covers} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";'
        'import {REMOTE_OPERATION_PROPERTY_V1 as capability,REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationTableV1 as operations,remoteBudgetV1 as budget} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";'
        'import {readFleetMachineV1 as machineFacts} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";'
        'import {readAttestationV1 as attest} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";'
        'const origin=' + json.dumps(worker) + ',environment=process.env,root=process.cwd(),facts=machineFacts(root);'
        'if(facts?.storeRoot===undefined)throw Error("fleet origin or store unavailable");'
        'const [registry,observed,requester,replica]=await Promise.all([workers(environment,environment.SEMIO_CAD_GATE_MEMO_ROOT),'
        'load({root,environment,timeoutMilliseconds:4500}),attest(facts.storeRoot,facts.originId),attest(facts.storeRoot,origin)]);'
        'const revision=requester?.cursors!==undefined&&replica?.cursors!==undefined?covers(requester.cursors,replica.cursors):undefined;'
        'if(registry===undefined||observed===undefined)throw Error("signed scheduler census unavailable");'
        'const worker=registry.workers.find(row=>row.origin===origin),machine=observed.table.machines.find(row=>row.origin===origin);'
        'const test=operations().get("test-file");if(test===undefined)throw Error("test-file operation is unavailable");'
        'const needed=budget(test,{memoryMegabytes:' + str(OPERATION_MEMORY_MB) + ',seconds:1800}).memoryMegabytes+policy.headroom.reserveMegabytes;'
        'const platform=[...required(host(' + json.dumps(platform) + '),registry.own,origin),{name:capability,value:"test"}];'
        'process.stdout.write(JSON.stringify({registered:worker!==undefined,compatible:worker!==undefined&&matches(platform,worker.properties),'
        'headroom:machine?.headroom===true,draining:worker?.draining,running:worker?.running,concurrency:worker?.concurrency,'
        'loadAge:machine?.ageSeconds,pressure:machine?.pressure,workerState:machine?.worker,claimWidth:machine?.claim?.width,operationRequiredMemoryMegabytes:needed,cutCovered:revision?.covered===true,behind:revision?.behind??[]}));',
    ]


SCHEDULER_WORKER = scheduler_worker_command(WORKER, "linux-x64")


def cache_has_physical_room(row, now):
    """💽️ Require a fresh measurement of usable bytes above the CAS reserve."""
    capacity = row.get("casCapacity")
    if not isinstance(capacity, dict):
        return False
    sampled_at, free, reserve = (capacity.get(key) for key in ("sampledAtMs", "freeBytes", "reserveBytes"))
    return (type(sampled_at) is int and 0 <= now - sampled_at < 30000
            and type(free) is int and type(reserve) is int and free > reserve >= 0)


def worker_has_slot(row):
    """🪪️ Require a compatible executor in the live scheduler census."""
    running, concurrency = row.get("running"), row.get("concurrency")
    return (row.get("registered") is True and row.get("compatible") is True
            and row.get("headroom") is True and row.get("draining") is False
            and type(running) is int and type(concurrency) is int and 0 <= running < concurrency)


def write_recovered(before, row):
    """🧾️ Require a newer write on the advertised active cache server."""
    if row.get("configured") is not True or row.get("source") != "fleet-facts" or row.get("serverFault") is not None or row.get("readOnly") is not False:
        return False
    if not isinstance(row.get("sampledAt"), str) or row["sampledAt"] <= before["sampledAt"] or not row.get("startedAt"):
        return False
    counts = row.get("sessionCAS")
    puts = counts.get("puts") if isinstance(counts, dict) else None
    previous = before["sessionCAS"]["puts"] if before["startedAt"] == row["startedAt"] else 0
    return type(puts) is int and puts > previous


def preflight_can_start(row):
    """🔏️ Hold offers until the worker has applied the requester's source cut."""
    return worker_has_slot(row) and row.get("cutCovered") is True and row.get("pressure") == "normal"


def scheduler_code_ready(record, expected, now):
    """🧭️ Check that the exact scheduler closure is both deployed and running."""
    if not isinstance(record, dict) or record.get("origin") != "g1-server":
        return False
    roles, stamp = record.get("roles"), record.get("atMs")
    role = roles.get("scheduler") if isinstance(roles, dict) else None
    if not isinstance(role, dict) or type(stamp) is not int:
        return False
    age, pid = role.get("ageSeconds"), role.get("pid")
    running = role.get("running")
    return (type(age) is int and age >= 0 and type(pid) is int and pid > 0
            and 0 <= now - stamp and now - stamp + age * 1000 < 120000
            and role.get("current") is True
            and isinstance(running, str) and re.fullmatch(r"[a-f0-9]{12}", running) is not None
            and running == role.get("disk") and (expected is None or running == expected))


def wire_result(raw, worker=WORKER):
    """🪪️ Identify a successful execution on the intended fleet worker."""
    if raw.get("version") != 1 or raw.get("kind") != "done" or raw.get("operation") != "test-file" or raw.get("worker") != worker:
        return None
    envelope = raw.get("result")
    if not isinstance(envelope, dict) or envelope.get("version") != 1 or envelope.get("kind") != "operation" or envelope.get("origin") != worker or envelope.get("status") != "done" or envelope.get("exitCode") != 0:
        return None
    result = envelope.get("result")
    return result if isinstance(result, dict) and result.get("version") == 1 and result.get("status") == "passed" else None


def preflight_passed(raw):
    """🧪️ Verify the census carried by the intended signed Linux worker."""
    return PREFLIGHT["preflight_passed"](wire_result(raw))


def original_unsubmitted():
    """🔏️ Check the exact original preflight and browser terminals before retrying."""
    pre = (OUT / "cad-platform-linux-x64-fleet-preflight.log").read_text().splitlines()
    browser = (OUT / "cad-platform-linux-x64-fleet-browser.log").read_text().splitlines()
    return (pre[-1:] == ["Fleet preflight exited 2"]
            and [line for line in pre if line.startswith("Fleet preflight exited ")] == pre[-1:]
            and any(line.startswith("no worker could take the operation: Content store answered 507 for cas/") for line in pre)
            and browser[-1:] == ["Existing preflight failed; no browser submitted"]
            and not any(line.startswith("Submitting signed browser test: ") for line in browser))


def fleet_attempt_output(kind, label, platform):
    """📄️ Locate the immutable output of one managed fleet attempt."""
    return OUT / f"cad-{platform.split('-', 1)[0]}-{label}-{kind}"


def attempt(kind, files, seconds, verify, say, *, label, worker=WORKER, platform="linux-x64", headroom=None):
    """📨️ Submit and verify the exact declared native file operation."""
    headroom_flags = [] if headroom is None else [f"--headroom={headroom}"]
    command = ["repo", "fleet", "run", "--on", worker, f"--platform={platform}", "--capability=test",
               f"--memory={OPERATION_MEMORY_MB}", f"--seconds={seconds}", *headroom_flags, "test-file", "--json", *files]
    env = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_FLEET_RUN_WIRE": "1"}
    say("Starting " + kind + " " + json.dumps(command, ensure_ascii=False))
    group = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
    base = fleet_attempt_output(kind, label, platform)
    with base.with_suffix(".json").open("x", encoding="utf-8") as output, base.with_suffix(".stderr.log").open("x", encoding="utf-8") as progress:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=output, stderr=progress, **group)
        try:
            code = process.wait(timeout=seconds+180)
        finally:
            CANONICAL["stop"](process)
    say(f"{kind} process exited {code}")
    return code == 0 and verify(json.loads(base.with_suffix(".json").read_text(encoding="utf-8")))


def browser_seconds():
    """⏱️ Reuse the authored browser and fleet deadline inputs."""
    suite = json.loads((ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🗂️suites/🔣️.json").read_text())["suites"][0]
    policy = json.loads((ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json").read_text())
    fleet = json.loads((ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json").read_text())["policy"]["budget"]
    return BROWSER["fleet_seconds"](suite,policy,fleet)


def linux_terminal_preflight(label, directory):
    """🔏️ Recover the exact cache sample preceding a terminal Linux preflight."""
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", label) or len(label) > 32:
        raise ValueError("Invalid predecessor label")
    fault = json.loads((directory / f"cad-linux-{label}-preflight.json").read_text())
    lines = (directory / f"cad-linux-{label}-watch.log").read_text().splitlines()
    prefix = "Observed newer accepted CAS writes "
    samples = [line.removeprefix(prefix) for line in lines if line.startswith(prefix)]
    if (fault.get("version") != 1 or fault.get("operation") != "test-file" or fault.get("kind") != "fault"
            or lines[-2:] != ["preflight process exited 2", "Linux preflight unverified. No browser submitted."]
            or any(line.startswith("Starting browser ") for line in lines) or len(samples) != 1):
        raise ValueError("The predecessor did not record one terminal Linux preflight fault")
    before = json.loads(samples[0])
    if not isinstance(before, dict) or type(before.get("sessionCAS", {}).get("puts")) is not int:
        raise ValueError("The predecessor did not record a cache write baseline")
    return before, fault["fault"]


def linux_upload_retry_baseline(label, directory=OUT):
    """💽️ Verify the named preflight ended at a typed upload refusal."""
    before, fault = linux_terminal_preflight(label, directory)
    if fault.get("code") != "fleet-store-full":
        raise ValueError("The predecessor did not record a Linux upload capacity refusal")
    return before


def linux_worker_departure_baseline(label, directory=OUT):
    """🚪️ Bind a departed worker PID to the typed fault and its accepted placement."""
    before, fault = linux_terminal_preflight(label, directory)
    progress = (directory / f"cad-linux-{label}-preflight.stderr.log").read_text().splitlines()
    detail = re.fullmatch(
        r"no worker could take the operation: 14 Worker [a-zA-Z0-9._-]+-([1-9][0-9]*) left and no other machine can take the action; run the action locally",
        fault.get("en", ""),
    )
    if fault.get("code") != "unavailable" or detail is None or f"test-file accepted by {WORKER}." not in progress:
        raise ValueError("The predecessor did not record a Linux worker departure after acceptance")
    sampled = datetime.fromisoformat(before["sampledAt"].replace("Z", "+00:00"))
    if sampled.tzinfo is None:
        raise ValueError("The predecessor's dispatch sample has no timezone")
    return before, int(detail[1]), int(sampled.timestamp() * 1000)


def replacement_agent(record, departed, sampled, now):
    """🌱️ Return the identity of a fresh worker generation newer than the failed placement."""
    if not isinstance(record, dict) or record.get("origin") != WORKER:
        return None
    roles, stamp = record.get("roles"), record.get("atMs")
    agent = roles.get("agent") if isinstance(roles, dict) else None
    if not isinstance(agent, dict) or type(stamp) is not int:
        return None
    pid, started, age = (agent.get(field) for field in ("pid", "startedMs", "ageSeconds"))
    return (pid if type(pid) is int and pid > 0 and pid != departed and type(started) is int
            and sampled < started <= stamp <= now and type(age) is int and age >= 0
            and now - stamp + age * 1000 < 120000 else None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", default="after-cas")
    parser.add_argument("--scheduler-code", help="Exact 12-digit running scheduler closure required before retry")
    recovery = parser.add_mutually_exclusive_group()
    recovery.add_argument("--after-upload-refusal", help="Require additional cache writes after the named Linux preflight")
    recovery.add_argument("--after-worker-departure", help="Require a new Linux agent and fresh cache writes after the named preflight")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", args.label) or len(args.label) > 32:
        parser.error("Provide a bounded lowercase attempt label")
    if args.scheduler_code is not None and not re.fullmatch(r"[a-f0-9]{12}", args.scheduler_code):
        parser.error("Provide a 12-digit lowercase scheduler closure")
    deadline = time.monotonic() + 14400
    with (OUT / f"cad-linux-{args.label}-watch.log").open("x", encoding="utf-8", buffering=1) as log:
        def say(line):
            print(line,file=log,flush=True)
        if not original_unsubmitted():
            say("Could not verify the exact unsubmitted Linux predecessor.")
            return 2
        departed = None
        try:
            if args.after_worker_departure is not None:
                before, departed, sampled = linux_worker_departure_baseline(args.after_worker_departure)
            elif args.after_upload_refusal is not None:
                before = linux_upload_retry_baseline(args.after_upload_refusal)
            else:
                before = json.loads((OUT / "cad-linux-cache-host-status-after-507.json").read_text())
        except (OSError, ValueError, TypeError, AttributeError, KeyError) as error:
            say(f"Could not verify the Linux cache baseline: {error}")
            return 2
        say(f"Owner PID {os.getpid()}; awaiting an accepted write from the advertised fleet cache.")
        if departed is not None:
            say(f"Awaiting a fresh {WORKER} agent after departure of PID {departed}.")
        reported, last_capacity, last_worker, eligible_at, eligible_pid = None, None, None, None, None
        census_env = {**os.environ, "SEMIO_CAD_GATE_MEMO_ROOT": str(OUT / f"cad-linux-{args.label}-memo")}
        pending_rollout = args.scheduler_code
        if pending_rollout is not None:
            say(f"Awaiting running g1-server scheduler closure {pending_rollout}.")
        while time.monotonic() < deadline:
            try:
                if pending_rollout is not None:
                    try:
                        code = json.loads((ORIGINS / "g1-server" / "sidecar-code.json").read_text())
                    except (OSError,ValueError):
                        code = None
                    if scheduler_code_ready(code, pending_rollout, time.time_ns() // 1_000_000):
                        say(f"Observed live scheduler closure {pending_rollout}.")
                        pending_rollout = None
                status = subprocess.run(STATUS,cwd=ROOT,capture_output=True,text=True,timeout=40)
                if status.returncode != 0:
                    raise ValueError(f"status command exit {status.returncode}")
                value = json.loads(status.stdout)
                if value.get("serverFault") is not None:
                    raise ValueError("advertised CAS observation failed")
                ready = PREFLIGHT["readiness"](ORIGINS,WORKER)
                if reported != "connected":
                    say("Read a status sample from the advertised cache.")
                    reported = "connected"
                capacity = value.get("casCapacity")
                has_room = cache_has_physical_room(value, time.time_ns() // 1_000_000)
                capacity_state = "room" if has_room else "unavailable" if capacity is None else "held"
                if capacity_state != last_capacity:
                    say("CAS partition " + capacity_state + " " + json.dumps(capacity))
                    last_capacity = capacity_state
                if not has_room:
                    eligible_at = None
                    time.sleep(ELIGIBILITY_POLL_SECONDS)
                    continue
                if pending_rollout is None and write_recovered(before,value) and ready and ready.get("platform") == "linux":
                    census = subprocess.run(SCHEDULER_WORKER, cwd=ROOT, env=census_env, capture_output=True, text=True, timeout=20)
                    if census.returncode != 0:
                        detail = next((line.strip() for line in census.stderr.splitlines() if line.strip()), "")[:200]
                        raise ValueError(f"signed scheduler status command exit {census.returncode} {detail}".rstrip())
                    worker = json.loads(census.stdout)
                    state = tuple(worker.get(key) for key in ("registered","compatible","headroom","draining","running","concurrency","cutCovered","behind","pressure"))
                    if state != last_worker:
                        say("Linux scheduler census " + json.dumps(worker, ensure_ascii=False))
                        last_worker = state
                    pid = None
                    if departed is not None:
                        agent = json.loads((ORIGINS / WORKER / "sidecar-code.json").read_text())
                        pid = replacement_agent(agent, departed, sampled, time.time_ns() // 1_000_000)
                    if preflight_can_start(worker) and (departed is None or pid is not None):
                        if eligible_at is None or eligible_pid != pid:
                            eligible_at, eligible_pid = time.monotonic(), pid
                            if pid is not None:
                                say(f"Observed replacement {WORKER} agent PID {pid}.")
                        elif time.monotonic() - eligible_at >= ELIGIBILITY_POLL_SECONDS:
                            say("Observed newer accepted CAS writes " + json.dumps(value,ensure_ascii=False))
                            break
                    else:
                        eligible_at = None
                    time.sleep(ELIGIBILITY_POLL_SECONDS)
                    continue
                eligible_at = None
            except (OSError,ValueError,TypeError,subprocess.TimeoutExpired) as error:
                eligible_at = None
                if reported != "failed":
                    say(f"Could not read fleet cache or Linux readiness ({error}).")
                    reported = "failed"
            time.sleep(120)
        else:
            say("No compatible Linux slot with current CAS writes before the recovery deadline.")
            return 124
        if not attempt("preflight",PREFLIGHT["TESTS"],1800,preflight_passed,say,label=args.label):
            say("Linux preflight unverified. No browser submitted.")
            return 2
        passed = attempt("browser",[BROWSER["TEST"]],browser_seconds(),
                         lambda raw: MANAGED["browser_result_passed"](wire_result(raw) or {}),say,label=args.label)
        say("Linux browser PASS" if passed else "Linux browser unverified or failed")
        return 0 if passed else 2


if __name__ == "__main__":
    signal.signal(signal.SIGTERM,BROWSER["terminate"])
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
