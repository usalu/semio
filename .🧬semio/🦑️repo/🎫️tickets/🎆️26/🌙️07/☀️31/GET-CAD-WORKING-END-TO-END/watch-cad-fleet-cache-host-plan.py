"""🗄️ Watch for the cache-host pickup rollout and obtain one signed CAS plan."""

import argparse
import json
import re
from pathlib import Path
import subprocess
import time

ORIGINS = Path("/Volumes/semio-store/v1/origins")
OWNER = ORIGINS / "g1-server"
PREVIOUS_START = 1796278940076
EXISTING_PLANS = ("382265b175b9", "6ff0cf494f88")
TERMINAL = {"done", "cancelled", "refused"}


def read(path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def cache_after_source(record, changed_ms, now_ms, running_code=None):
    """🪪️ Recognize a fresh cache process that started after the source change."""
    if not isinstance(record, dict) or record.get("origin") != OWNER.name:
        return False
    roles, stamp = record.get("roles"), record.get("atMs")
    cache = roles.get("cache") if isinstance(roles, dict) else None
    if not isinstance(cache, dict) or type(stamp) is not int:
        return False
    pid, started, age, running = (cache.get(key) for key in ("pid", "startedMs", "ageSeconds", "running"))
    if not (type(pid) is int and pid > 0 and type(started) is int and changed_ms < started <= stamp
            and type(age) is int and age >= 0 and 0 <= now_ms - stamp
            and now_ms - stamp + age * 1000 < 120000
            and isinstance(running, str) and re.fullmatch(r"[a-f0-9]{12}", running)):
        return False
    if running_code is not None:
        return running == running_code
    return cache.get("current") is True and running == cache.get("disk")


def wait_for_rollout(after_source, deadline, running_code=None):
    changed_ms = after_source.stat().st_mtime_ns // 1_000_000
    print("Waiting for a cache role newer than the collector source", flush=True)
    while time.monotonic() < deadline:
        record = read(OWNER / "sidecar-code.json")
        if cache_after_source(record, changed_ms, time.time_ns() // 1_000_000, running_code):
            cache = record["roles"]["cache"]
            print("Cache role reloaded after the collector change", cache["pid"], cache["running"], flush=True)
            return
        time.sleep(20)
    raise TimeoutError("The live cache role did not reload")


def signed_terminal(report, request):
    """🔏️ Accept only a terminal result verified by the fleet status command."""
    if not isinstance(report, dict) or report.get("id") != request or report.get("target") != OWNER.name:
        return None
    result = report.get("result")
    if not isinstance(result, dict):
        return None
    if (result.get("origin") != OWNER.name or result.get("id") != request or result.get("dryRun") is not True
            or report.get("state") != result.get("state") or result.get("state") not in TERMINAL
            or not isinstance(result.get("finishedAtMs"), int)):
        return None
    return result


def usable_plan(result):
    """📐️ Recognize a completed content-store preview with a byte estimate."""
    classes = result.get("classes")
    if result.get("state") != "done" or not isinstance(classes, list) or len(classes) != 1:
        return False
    entry = classes[0]
    return (isinstance(entry, dict) and entry.get("class") == "content-store" and entry.get("state") == "dry-run"
            and isinstance(entry.get("bytes"), int) and entry["bytes"] >= 0)


def wait_for_signed_terminal(request, deadline):
    """⌛️ Follow the same signed request past a client-side expiry."""
    print(f"Following signed cache plan {request} until its worker reports a terminal result", flush=True)
    while time.monotonic() < deadline:
        try:
            status = subprocess.run(["repo", "fleet", "collect", "status", request, "--json", "--lang=en"],
                                    capture_output=True, text=True, timeout=30, check=False)
            result = signed_terminal(json.loads(status.stdout), request) if status.returncode in (0, 1) else None
        except (OSError, ValueError, subprocess.TimeoutExpired):
            result = None
        if result is not None:
            print(json.dumps(result, ensure_ascii=False, indent=2), flush=True)
            return result
        time.sleep(20)
    raise TimeoutError(f"No verified worker terminal for cache plan {request}")


def retry_plan_once(source, predecessor, deadline):
    """🗄️ Obtain one revised dry plan after the preceding owner has settled."""
    if usable_plan(wait_for_signed_terminal(predecessor, deadline)):
        return 0
    wait_for_rollout(source, deadline)
    sent = subprocess.run(["repo", "fleet", "collect", OWNER.name, "--what=content-store", "--dry-run",
                           "--no-wait", "--json", "--lang=en"], capture_output=True, text=True, timeout=60, check=True)
    request, = json.loads(sent.stdout)["requests"]
    if request.get("target") != OWNER.name or not re.fullmatch(r"[a-f0-9]{12}", request.get("id", "")):
        raise ValueError("The fleet did not identify one exact cache-host request")
    print(f"Submitted one signed cache plan {request['id']}", flush=True)
    return 0 if usable_plan(wait_for_signed_terminal(request["id"], deadline)) else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--after-source", type=Path)
    parser.add_argument("--running-code", help="Accept this exact observed cache closure while newer code lands")
    parser.add_argument("--retry-after")
    args = parser.parse_args()
    if args.running_code is not None and (not args.after_source or args.retry_after or not re.fullmatch(r"[a-f0-9]{12}", args.running_code)):
        parser.error("--running-code requires a 12-digit closure and --after-source")
    deadline = time.monotonic() + 21600
    if args.retry_after is not None:
        if args.after_source is None or not re.fullmatch(r"[a-f0-9]{12}", args.retry_after):
            parser.error("--retry-after requires a signed request id and --after-source")
        return retry_plan_once(args.after_source, args.retry_after, deadline)
    if args.after_source:
        wait_for_rollout(args.after_source, deadline, args.running_code)
        return subprocess.run(["repo", "fleet", "collect", OWNER.name, "--what=content-store", "--dry-run", "--wait=1200", "--json"], check=False).returncode
    print("Waiting for the g1-server cache role or its requested dry run", flush=True)
    while time.monotonic() < deadline:
        if any((OWNER / f"collect-result-{request}.json").exists() for request in EXISTING_PLANS):
            break
        record = read(OWNER / "sidecar-code.json")
        cache = record.get("roles", {}).get("cache", {})
        if record.get("origin") == OWNER.name and cache.get("current") is True and cache.get("running") == cache.get("disk") and cache.get("startedMs", 0) > PREVIOUS_START:
            print("Cache role reloaded", cache["pid"], cache["running"], flush=True)
            break
        time.sleep(20)
    else:
        raise TimeoutError("The live cache role did not reload")

    expires = max((read(ORIGINS / "g1-m16" / f"collect-request-{request}.json").get("request", {}).get("expiresAtMs", 0)
                   for request in EXISTING_PLANS), default=0) / 1000
    running_reported = False
    while time.monotonic() < deadline:
        results = [(request, read(OWNER / f"collect-result-{request}.json").get("result", {}))
                   for request in EXISTING_PLANS]
        for request, result in results:
            if result.get("state") == "done":
                return subprocess.run(["repo", "fleet", "collect", "status", request, "--json"], check=False).returncode
        if all(result.get("state") in TERMINAL for _, result in results):
            return subprocess.run(["repo", "fleet", "collect", "status", EXISTING_PLANS[0], "--json"], check=False).returncode
        active = any(result.get("state") in {"picked-up", "running"} for _, result in results)
        if active and not running_reported:
            print("Waiting on the cache host's running dry plan", flush=True)
            running_reported = True
        if not active and time.time() >= expires:
            break
        time.sleep(8)
    else:
        raise TimeoutError("The live cache plan did not finish")
    return subprocess.run(["repo", "fleet", "collect", OWNER.name, "--what=content-store", "--dry-run", "--wait=180", "--json"], check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
