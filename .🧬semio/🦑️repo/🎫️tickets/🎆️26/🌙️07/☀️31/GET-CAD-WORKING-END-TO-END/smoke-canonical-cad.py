"""🌐 Verify that the normal CAD launcher serves the digest-checked existing activation."""

import argparse
import hashlib
import json
import os
import platform
import re
import runpy
import signal
import socket
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]
TARGET = "@semio-tech/framework-os-dev:dev-cad-react-prototype"
RUNTIMES = ("macos", "windows", "linux", "devcontainer")
BROWSER_ADMISSION_SECONDS = 3600
BROWSER_RUNTIME_SECONDS = 1800


def runtime_witness(system, architecture, development_container, linux_container):
    """🪪️ Distinguishes the declared development container from a native launcher."""
    native = {"Darwin": "macos", "Windows": "windows", "Linux": "linux"}.get(system, "unknown")
    runtime = native
    if native == "linux":
        if linux_container:
            runtime = "devcontainer" if development_container else "linux-container"
        elif development_container:
            runtime = "unverified-devcontainer"
    return {"runtime": runtime, "system": system, "architecture": architecture,
            "developmentContainer": development_container, "linuxContainerMarker": linux_container}


def stop(process):
    if process.poll() is not None:
        return
    if os.name == "nt":
        process.send_signal(signal.CTRL_BREAK_EVENT)
    else:
        os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=15)
    except subprocess.TimeoutExpired:
        if os.name == "nt":
            process.kill()
        else:
            os.killpg(process.pid, signal.SIGKILL)
        process.wait()


def wait_browser(browser, started, log):
    """⏳ Admit one canonical browser run separately from its finite execution budget."""
    deadline = time.monotonic() + BROWSER_ADMISSION_SECONDS
    while not started.is_file():
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            print(f"Canonical CAD browser admission did not finish in {BROWSER_ADMISSION_SECONDS} seconds", file=log, flush=True)
            return 124
        try:
            code = browser.wait(timeout=min(1, remaining))
        except subprocess.TimeoutExpired:
            continue
        if not started.is_file():
            print("Canonical CAD browser command exited before the journey started", file=log, flush=True)
            return code or 2
        return code
    print("Canonical CAD browser journey started after admission", file=log, flush=True)
    try:
        return browser.wait(timeout=BROWSER_RUNTIME_SECONDS)
    except subprocess.TimeoutExpired:
        print(f"Canonical CAD browser journey exceeded {BROWSER_RUNTIME_SECONDS} execution seconds", file=log, flush=True)
        return 124


def verify_browser(url, environment, group, log, output):
    roster_path = TICKET / "canonical-cad-surface-checks.json"
    try:
        roster = roster_path.read_bytes()
        labels = json.loads(roster)
        if not isinstance(labels, list) or not labels or any(not isinstance(label, str) or not label for label in labels):
            raise ValueError("the canonical CAD roster needs named browser checks")
        expected = set(labels)
        if len(expected) != len(labels):
            raise ValueError("the canonical CAD roster has duplicate named checks")
    except (OSError, ValueError) as error:
        print(f"Canonical CAD roster refused: {error}", file=log, flush=True)
        return 2
    print(f"Canonical CAD authored roster sha256 {hashlib.sha256(roster).hexdigest()}", file=log, flush=True)
    output.mkdir(parents=True, exist_ok=True)
    started = output / "cad-journey.started"
    started.unlink(missing_ok=True)
    browser_environment = {
        **environment,
        "CAD_URL": url,
        "CAD_JOURNEY_OUTPUT": str(output),
        "SEMIO_CAD_JOURNEY_STARTED": str(started),
        "CAD_ARCHIVE_PROBE": "1",
        "CAD_BROWSER_LIFECYCLE_TRACE": "1",
    }
    receipt = output / "cad-journey.json"
    receipt.unlink(missing_ok=True)
    command = [
        "repo", "capacity", "run", "--lang=en", "--memory=3072", "--cpu=2", "--",
        "repo", "tools", "exec", "--light", "bun", "--",
        str(TICKET / "cad-journey.ts"), "en", "de",
    ]
    browser = subprocess.Popen(command, cwd=ROOT, env=browser_environment, stdout=log, stderr=subprocess.STDOUT, **group)
    try:
        code = wait_browser(browser, started, log)
        if code:
            print(f"Canonical CAD browser journey exited {code}", file=log, flush=True)
            return code
        if not receipt.is_file():
            print("Canonical CAD browser journey emitted no receipt", file=log, flush=True)
            return 2
        verdicts = json.loads(receipt.read_text(encoding="utf-8"))
        try:
            unchanged = roster_path.read_bytes() == roster
        except OSError:
            unchanged = False
        if not unchanged:
            print("Canonical CAD authored roster changed before the receipt was accepted", file=log, flush=True)
            return 2
        if not isinstance(verdicts, list):
            print("Canonical CAD browser receipt must contain a list", file=log, flush=True)
            return 2
        passed = {
            row["step"] for row in verdicts
            if isinstance(row, dict) and isinstance(row.get("step"), str) and row.get("pass") is True
        }
        missing, extra = sorted(expected - passed), sorted(passed - expected)
        print(f"Canonical CAD named browser checks {len(passed & expected)}/{len(expected)}", file=log, flush=True)
        if missing or extra:
            print(f"Missing checks {missing}; unexpected checks {extra}", file=log, flush=True)
        return 0 if len(verdicts) == len(expected) and passed == expected else 2
    finally:
        stop(browser)


def collect_managed_reference(environment, group, log, path, selector):
    catalog = environment.get("SEMIO_PLUGIN_CATALOG")
    if catalog is None:
        publication = ROOT / "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"
        catalog = json.loads(publication.read_text(encoding="utf-8"))["outputRoot"]
    catalog = (ROOT / catalog).resolve()
    path.unlink(missing_ok=True)
    command = [
        "repo", *selector, "run", "@semio-tech/framework-os-dev:plugin-reference",
        "--configuration=prototype", "--", "cad", "--catalog", str(catalog),
    ]
    with path.with_suffix(".stdout.log").open("w+", encoding="utf-8") as output:
        reader = subprocess.Popen(command, cwd=ROOT, env=environment, stdout=output, stderr=log, **group)
        try:
            code = reader.wait(timeout=900)
        except subprocess.TimeoutExpired:
            print("Issued CAD reference reader exceeded 900 seconds", file=log, flush=True)
            return 124
        finally:
            stop(reader)
        if code:
            print(f"Issued CAD reference reader exited {code}", file=log, flush=True)
            return code
        output.seek(0)
        matches = []
        for line in output:
            try:
                row = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(row, dict) and row.get("identity") == "published" and row.get("pluginId") == "cad":
                matches.append(row)
        if len(matches) != 1:
            print(f"Issued CAD reference reader emitted {len(matches)} matching publications", file=log, flush=True)
            return 2
        path.write_text(json.dumps(matches[0]) + "\n", encoding="utf-8")
    return 0


def await_managed_producers(log, timeout):
    pending = {
        "canonical-cad-renderer-wasm-after-lock-refusal.log": "Renderer producer batch exit ",
        "canonical-cad-font-after-scheduler-lock-retry.log": "Canonical CAD font producer exit ",
    }
    deadline = time.monotonic() + timeout
    print("Waiting for the managed renderer and font producer verdicts", file=log, flush=True)
    while pending:
        for name, prefix in list(pending.items()):
            path = GENERATED / name
            try:
                with path.open("rb") as receipt:
                    receipt.seek(0, os.SEEK_END)
                    receipt.seek(max(0, receipt.tell() - 4096))
                    lines = receipt.read().decode("utf-8", errors="replace").splitlines()
            except FileNotFoundError:
                continue
            result = next((line.removeprefix(prefix) for line in reversed(lines) if line.startswith(prefix)), "")
            if not result.lstrip("-").isdecimal():
                continue
            code = int(result)
            print(f"{prefix}{code}", file=log, flush=True)
            if code:
                return code if code > 0 else 128 - code
            del pending[name]
        if not pending:
            return 0
        if time.monotonic() >= deadline:
            print(f"Waiting for producer verdicts timed out: {', '.join(pending)}", file=log, flush=True)
            return 124
        time.sleep(5)
    return 0


def recovery_smoke_owner(prefix, owner_pid, lines, command):
    """🔐️ Bind the recovery executor to its waiting owner and Hub claim."""
    priority = (GENERATED / f"{prefix}-priority-wait.log").read_text(encoding="utf-8").splitlines()
    if len(priority) != 2 or priority[1] != "Priority owners retired; checking exact Hub and Stdio terminals":
        return False
    birth = re.fullmatch(
        rf"Managed browser waiter PID {owner_pid}; awaiting bound Hub job ([0-9a-f-]{{36}}) and priority owners \[.*\]",
        priority[0],
    )
    if birth is None:
        return False
    claim = json.loads((GENERATED / "cad-managed-artifact-refusal-recovery.claim.json").read_text(encoding="utf-8"))
    custody = claim.get("hubCustody") if isinstance(claim, dict) else None
    start = "Starting browser-managed: " + json.dumps(command, ensure_ascii=False)
    return (
        isinstance(custody, dict) and claim.get("version") == 1
        and claim.get("hubJob") == custody.get("jobId") == birth[1]
        and [line for line in lines if line.startswith("Starting browser-managed: ")] == [start]
        and lines[-1:] == ["browser-managed exit 0"]
    )


def await_managed_smoke(log, label, owner_pid, timeout):
    """🔗️ Wait for the selected managed smoke and require its exact executed result."""
    managed = runpy.run_path(str(TICKET / "watch-cad-managed-after-warm.py"))
    deadline = time.monotonic() + timeout
    print(f"Waiting for managed CAD smoke owner {owner_pid} ({label})", file=log, flush=True)
    while managed["ALIVE"](owner_pid):
        if time.monotonic() >= deadline:
            return 124
        time.sleep(5)
    prefix = "cad-managed-after-artifact-refusal" if label is None else f"cad-managed-after-warm-{label}"
    try:
        lines = (GENERATED / f"{prefix}-watch.log").read_text(encoding="utf-8").splitlines()
        result = json.loads((GENERATED / f"{prefix}-browser-managed.stdout.log").read_text(encoding="utf-8"))
        if label is None:
            matches_owner = recovery_smoke_owner(prefix, owner_pid, lines, managed["PHASES"][1][1])
        else:
            start = "Starting browser-managed: " + json.dumps(managed["PHASES"][1][1], ensure_ascii=False)
            matches_owner = bool(
                lines and lines[0].startswith(f"Managed watcher PID {owner_pid}; awaiting ")
                and [line for line in lines if line.startswith("Starting browser-managed: ")] == [start]
                and lines[-1:] == ["browser-managed exit 0"]
            )
    except (OSError, ValueError):
        print("Managed CAD smoke verdict is missing or unreadable", file=log, flush=True)
        return 2
    terminal = [line for line in lines if line.startswith("browser-managed exit ")]
    if not (matches_owner and terminal == ["browser-managed exit 0"] and managed["browser_result_passed"](result)):
        print("Managed CAD smoke lacks the successful executed-suite verdict", file=log, flush=True)
        return 2
    print(f"Managed CAD smoke owner {owner_pid} verified", file=log, flush=True)
    return 0


def wait_launcher(process, path, url, seconds, log, chunk_size=65536):
    """🔎 Read each launcher-log byte once while awaiting the readiness marker and HTTP."""
    marker = b"serving cad for agent"
    tail = b""
    seen = False
    deadline = time.monotonic() + seconds
    with path.open("rb") as source:
        while time.monotonic() < deadline:
            code = process.poll()
            if code is not None:
                print(f"Canonical CAD launcher exited before HTTP readiness ({code})", file=log, flush=True)
                return code or 2
            remaining = max(0, os.fstat(source.fileno()).st_size - source.tell()) if not seen else 0
            while remaining and not seen:
                chunk = source.read(min(chunk_size, remaining))
                if not chunk:
                    break
                remaining -= len(chunk)
                window = tail + chunk
                seen = marker in window
                tail = window[-(len(marker) - 1):]
            if seen:
                try:
                    with urllib.request.urlopen(url, timeout=2) as response:
                        if response.status == 200:
                            return 0
                except (TimeoutError, urllib.error.URLError):
                    pass
            time.sleep(2)
    print(f"Canonical CAD launcher did not serve HTTP within {seconds} seconds", file=log, flush=True)
    return 124


def reference_custody(reference):
    """🔏️ Bind the exact independent reference bytes used by both served checks."""
    if reference[0] == "--managed-reference":
        path = Path(reference[1])
        with path.open("rb") as source:
            return ("managed", hashlib.file_digest(source, "sha256").hexdigest())
    digest, directory = reference
    files = sorted(path for path in Path(directory).iterdir() if re.fullmatch(r"semio_hub_cad_component\.core\d*\.wasm", path.name))
    if not files:
        raise ValueError("no independent CAD core reference")
    rows = []
    for path in files:
        with path.open("rb") as source:
            rows.append((path.name, hashlib.file_digest(source, "sha256").hexdigest()))
    return ("transpiled", digest, tuple(rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("digest", nargs="?", help="SHA-256 of the independently verified exported CAD component")
    parser.add_argument("--managed-reference", type=Path, help="Independent reference from the issued managed publication reader")
    parser.add_argument("--collect-managed-reference", action="store_true", help="Run the issued publication reader after HTTP readiness")
    parser.add_argument(
        "--transpiled", type=Path,
        help="Expected transpiler output for that same component",
    )
    parser.add_argument("--startup-seconds", type=int, default=360)
    parser.add_argument("--log-name", default="canonical-cad-start")
    parser.add_argument("--tool", choices=("nx", "semio", "bazel"))
    parser.add_argument("--require-runtime", choices=RUNTIMES, help="Require a specific runtime for platform acceptance")
    parser.add_argument("--server-only", action="store_true")
    parser.add_argument("--with-dependencies", action="store_true", help="Require the declared prepare and activation dependencies")
    parser.add_argument("--after-managed-producers", action="store_true", help="Start after the two current producer runs have succeeded")
    parser.add_argument("--after-managed-label", help="Wait for the named managed CAD smoke attempt")
    parser.add_argument("--after-managed-recovery", action="store_true", help="Wait for the recorded managed CAD artifact-refusal recovery")
    parser.add_argument("--managed-watcher-pid", type=int, help="Exact managed CAD smoke owner")
    args = parser.parse_args()
    await_smoke = args.after_managed_label is not None or args.after_managed_recovery
    if args.after_managed_label is not None and (args.after_managed_recovery or not re.fullmatch(r"[a-z0-9-]+", args.after_managed_label)):
        parser.error("--after-managed-label requires a valid label and cannot be combined with --after-managed-recovery")
    if await_smoke != (args.managed_watcher_pid is not None) or (await_smoke and args.managed_watcher_pid <= 0):
        parser.error("A managed predecessor and a positive --managed-watcher-pid must be supplied together")
    if args.after_managed_recovery and not args.with_dependencies:
        parser.error("--after-managed-recovery requires --with-dependencies")
    system = platform.system()
    linux_container = system == "Linux" and any(Path(marker).is_file() for marker in ("/.dockerenv", "/run/.containerenv"))
    runtime = runtime_witness(system, platform.machine(), os.environ.get("DEVCONTAINER") == "true", linux_container)
    if args.require_runtime is not None and runtime["runtime"] != args.require_runtime:
        parser.error(f"required runtime {args.require_runtime} but observed {runtime['runtime']}")
    if Path(args.log_name).name != args.log_name:
        parser.error("--log-name must be a basename")
    collected = GENERATED / f"{args.log_name}-reference.json"
    if args.collect_managed_reference:
        if args.managed_reference is not None or args.digest is not None or args.transpiled is not None:
            parser.error("--collect-managed-reference requires no other reference option")
        reference = ["--managed-reference", str(collected)]
    elif args.managed_reference is not None:
        if args.digest is not None or args.transpiled is not None:
            parser.error("--managed-reference cannot be combined with a digest or --transpiled")
        reference = ["--managed-reference", str(args.managed_reference.resolve())]
    else:
        if args.digest is None:
            parser.error("provide an exported component digest or --managed-reference")
        transpiled = args.transpiled or GENERATED / "native-stage/📐️cad/transpiled"
        reference = [args.digest, str(transpiled.resolve())]
    path = GENERATED / f"{args.log_name}.log"
    with path.open("x" if await_smoke else "w", encoding="utf-8") as log:
        print(f"Canonical CAD runtime {json.dumps(runtime)}", file=log, flush=True)
        if await_smoke:
            code = await_managed_smoke(log, args.after_managed_label, args.managed_watcher_pid, 72000)
            if code:
                return code
        if args.after_managed_producers:
            code = await_managed_producers(log, 14400)
            if code:
                return code
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        url = f"http://127.0.0.1:{port}/"
        environment = {**os.environ, "S_LOCAL_ONLY": "1", "S_OS_PORT": str(port), "SEMIO_LANGUAGE": "en"}
        group = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
        selector = [f"--tool={args.tool}"] if args.tool else []
        command = ["repo", *selector, "run", TARGET]
        if not args.with_dependencies:
            command.append("--exclude-dependencies")
        process = subprocess.Popen(command, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, **group)
        try:
            code = wait_launcher(process, path, url, args.startup_seconds, log)
            if code:
                return code
            if args.collect_managed_reference:
                code = collect_managed_reference(environment, group, log, collected, selector)
                if code:
                    return code
            if not args.server_only:
                try:
                    reference_before = reference_custody(reference)
                except (OSError, ValueError) as error:
                    print(f"Canonical CAD reference custody refused: {error}", file=log, flush=True)
                    return 2
            verify = ["repo", "tools", "exec", "--light", "bun", "--", str(TICKET / "verify-served-cad.ts"), url, *reference]
            descriptor_command = ["repo", "tools", "exec", "--light", "python", "--", str(TICKET / "check-staged-descriptors.py"), "--base", url]
            result = subprocess.run(verify, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, timeout=240)
            print(f"Canonical CAD digest check exit {result.returncode}", file=log, flush=True)
            if result.returncode:
                return result.returncode
            if args.server_only:
                descriptors = subprocess.run(descriptor_command, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, timeout=240)
                print(f"Canonical CAD descriptor check exit {descriptors.returncode}", file=log, flush=True)
                return descriptors.returncode
            def same_reference():
                try:
                    return reference_custody(reference) == reference_before
                except (OSError, ValueError):
                    return False
            def check_descriptors():
                result = subprocess.run(descriptor_command, cwd=ROOT, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=240)
                print(result.stdout, file=log, end="", flush=True)
                return result
            descriptors = check_descriptors()
            print(f"Canonical CAD descriptor check exit {descriptors.returncode}", file=log, flush=True)
            if descriptors.returncode:
                return descriptors.returncode
            if not descriptors.stdout or not same_reference() or process.poll() is not None:
                print("Canonical CAD reference or launcher changed before browser", file=log, flush=True)
                return 2
            code = verify_browser(url, environment, group, log, GENERATED / args.log_name)
            if code:
                return code
            if not same_reference() or process.poll() is not None:
                print("Canonical CAD reference or launcher changed during browser", file=log, flush=True)
                return 2
            result = subprocess.run(verify, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, timeout=240)
            print(f"Canonical CAD post-browser digest check exit {result.returncode}", file=log, flush=True)
            if result.returncode:
                return result.returncode
            after = check_descriptors()
            print(f"Canonical CAD post-browser descriptor check exit {after.returncode}", file=log, flush=True)
            if after.returncode:
                return after.returncode
            if after.stdout != descriptors.stdout or not same_reference() or process.poll() is not None:
                print("Canonical CAD descriptors, reference or launcher changed during browser", file=log, flush=True)
                return 2
            return 0

        finally:
            stop(process)


def interrupt(_signum, _frame):
    raise KeyboardInterrupt


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupt)
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
