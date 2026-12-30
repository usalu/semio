"""🧪️ Runs the Block test packages of the frozen copy one per call, each under a capacity grant (top priority in both queues)."""
import os, re, signal, subprocess, sys, time
from pathlib import Path

ROOT = "/Users/ueli/Documents/semio"
HERE = Path(__file__).resolve().parent
OUT = Path("/private/tmp/claude-501/s/068211072079/tests-f")
BUILD = Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane")
B = "✏️s/🔌️plugins/🧱️block"
VCS = "✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs"
PACKAGES = [
    (f"{B}/🗿️artifacts/🧊️3d", "semio-s-artifact-block-3d-editor", ""),
    (f"{B}/🗿️artifacts/◻️2d", "semio-s-artifact-block-2d-editor", ""),
    (f"{B}/🗿️artifacts/🖐️5d", "semio-s-artifact-block-5d-editor", ""),
    (f"{B}/🗿️artifacts/🧊️3d", "semio-s-artifact-block-3d-editor-modes", ""),
    (f"{B}/🗿️artifacts/🧊️3d", "semio-s-artifact-block-3d-editor-commands", ""),
    (B, "semio-s-plugin-block-exchange", ""),
    (".", "semio-os-store-text-io", ""),
    (B, "semio-s-plugin-block-hubs", "brep"),
    (f"{B}/🗿️artifacts/◻️2d", "semio-s-artifact-block-2d", ""),
    (f"{B}/🗿️artifacts/🧊️3d", "semio-s-artifact-block-3d", ""),
    (f"{B}/🗿️artifacts/🖐️5d", "semio-s-artifact-block-5d", ""),
    (f"{B}/🗿️artifacts/◻️2d", "semio-s-artifact-block-2d-editor-tests", ""),
    (f"{B}/🗿️artifacts/🖐️5d", "semio-s-artifact-block-5d-editor-tests", ""),
    ("🧰️framework", "semio-ui-contract", ""),
    (VCS, "semio-s-artifact-vcs-vcs-editor", ""),
]
QUEUE_WAIT, NEEDED_MB, FLOOR_GIB = 900, 6800, 12
GRANT, JOBS = 2560, 2
if sys.argv[1:]:
    PACKAGES = [next((row for row in PACKAGES if row[1] == name), (".", name, "")) for name in sys.argv[1:]]


def say(text):
    line = f"{time.strftime('%H:%M:%S')} {text}"
    print(line, flush=True)
    with (OUT / "suite.log").open("a") as file:
        file.write(line + "\n")


def available_mb():
    text = subprocess.run(["vm_stat"], capture_output=True, text=True).stdout
    page = int(re.search(r"page size of (\d+)", text).group(1))
    return sum(int(n) for n in re.findall(r"Pages (?:free|inactive|speculative|purgeable):\s+(\d+)", text)) * page // 1048576


def free_gib():
    stat = os.statvfs("/")
    return stat.f_bavail * stat.f_frsize // 2**30


def repo(*arguments):
    return subprocess.run(["repo", *arguments], cwd=ROOT, capture_output=True, text=True, timeout=120).stdout


def prioritize(leader):
    group = subprocess.run(["ps", "axo", "pid,ppid"], capture_output=True, text=True).stdout.split("\n")
    family = {leader}
    for _ in range(8):
        family |= {int(row.split()[0]) for row in group[1:] if row.split() and int(row.split()[1]) in family}
    for row in repo("capacity", "status").split("\n"):
        found = re.search(r"waiting (\S+) command: .*pid (\d+)", row)
        if found and int(found.group(2)) in family:
            repo("scheduler", "prioritize", found.group(1), "--priority=top")
    for row in repo("scheduler", "status").split("\n"):
        found = re.search(r"(capacity run#[0-9a-f]{64}) \[(?!top)[^\]]*\] \[124c177e[^\]]*\] " + str(GRANT) + " MB", row) or re.search(r"(capacity run#[0-9a-f]{64}) \[124c177e[^\]]*\] " + str(GRANT) + " MB", row)
        if found:
            repo("scheduler", "prioritize", found.group(1), "--priority=top")


def run(workspace, package, features):
    log = OUT / f"native-test-{package}.log"
    command = [str(HERE / "🏗️native-block-check.sh"), f"test-{package}", workspace, "test", "-p", package, "--lib", "--tests", "--no-fail-fast"]
    if features:
        command += ["--features", features]
    environment = {**os.environ, "OUT": str(OUT), "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"}
    native = False
    for attempt in range(1, 25):
        while (OUT / "PAUSE").exists():
            time.sleep(5)
        log.unlink(missing_ok=True)
        done = OUT / f"done-{package}"
        done.unlink(missing_ok=True)
        wrapped = ["/bin/bash", "-c", '"$@"; echo $? > "$0"', str(done), *command]
        queued = subprocess.Popen(["repo", "capacity", "run", f"--memory={GRANT}", f"--cpu={JOBS}", "--", *wrapped], cwd=ROOT, env={**environment, "J": str(JOBS)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        started = time.time()
        while queued.poll() is None and not log.exists() and time.time() - started < QUEUE_WAIT:
            time.sleep(20)
            if not log.exists():
                try:
                    prioritize(queued.pid)
                except (subprocess.TimeoutExpired, OSError, ValueError, IndexError):
                    pass
        if log.exists():
            say(f"{package}: admitted by the queue after {int(time.time() - started)}s")
            while queued.poll() is None and not done.exists():
                time.sleep(10)
            try:
                queued.wait(timeout=60)
            except subprocess.TimeoutExpired:
                os.killpg(queued.pid, signal.SIGTERM)
                queued.wait()
            route, code = "queue", int(done.read_text()) if done.exists() else queued.returncode
        else:
            if queued.poll() is None:
                os.killpg(queued.pid, signal.SIGTERM)
                queued.wait()
            if not native or available_mb() < NEEDED_MB:
                say(f"{package}: not admitted in {QUEUE_WAIT}s ({available_mb()} MB available), attempt {attempt} queues again")
                continue
            say(f"{package}: not admitted in {QUEUE_WAIT}s, native -j 2 with {available_mb()} MB available")
            code = subprocess.run(command, cwd=ROOT, env={**environment, "J": "2"}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
            route = "native"
        text = log.read_text(errors="replace") if log.exists() else ""
        if not re.search(r"^test result|^error(\[|:)", text, re.M):
            native = native and route != "native"
            say(f"{package}: ended without a result ({route}, exit {code}; the memory guard ends ungranted runs), attempt {attempt} repeats")
            time.sleep(30)
            continue
        return route, text
    return "none", ""


def summary(package, route, text):
    results = re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed", text, re.M)
    failed = re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M)
    overflow = re.findall(r"thread '([^']+)'.*has overflowed its stack", text)
    compile_errors = len(re.findall(r"^error\[", text, re.M))
    key = re.findall(r"^test (\S*(?:every_saved_document|history_edits_end_to_end|switching_the_example)\S*) \.\.\. (\w+)", text, re.M)
    say(f"RESULT {package} [{route}] passed {sum(int(p) for p, _ in results)} failed {sum(int(f) for _, f in results)} compile-errors {compile_errors} overflow {overflow} failing {failed} key {key}" + ("" if results else " NO TEST RESULT: " + " | ".join(re.findall(r"^error[^\n]{0,200}", text, re.M)[:4])))


for workspace, package, features in PACKAGES:
    while (OUT / "PAUSE").exists():
        time.sleep(5)
    if free_gib() < FLOOR_GIB:
        say(f"STOP: {free_gib()} GiB free before {package}")
        sys.exit(1)
    route, text = run(workspace, package, features)
    summary(package, route, text)
    for binary in (BUILD / "b/debug/build" / package).glob("*/out/*"):
        if binary.is_file() and os.access(binary, os.X_OK):
            binary.unlink()
    say(f"free {free_gib()} GiB")
say("SUITE DONE")
