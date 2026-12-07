"""🧭 Supervise the existing Hub owner and one isolated bilingual acceptance attempt."""
import ctypes
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
GENERATED = HERE / "🗑️generated"
OWNER_LOG = GENERATED / "presence-live-hub.log"
OWNER_PID = 78594
OWNER_BIRTH = "Sun Dec  6 02:45:45 2026"
MARKER = b"[dev-local-hub] ready"
MAXIMUM_LOG_BYTES = 32 * 1024 * 1024
REQUIRED = [
    "hub: two different users sign in through the shell's hub form",
    "hub: user1 creates and shares a space; user2 opens it, both see the studio",
    "hub: user1 creates a sourcing curation document and user2 opens the same one",
    "hub: both browsers execute the sourcing module from the trusted generation",
    "presence: each user's roster lists the other user, accessibly named in the language",
    "presence: user1's hover and selection of a Pool row mark that row for user2, localized, and not for user1",
    "presence: user2's Grid marks the object user1 selected",
    "presence: user2's selection and hover mark the row for user1",
    "sync: user1's curation edit appears for user2 through the hub",
    "sync: user2's curation edit appears for user1 and both documents converge",
    "link: a 5 s link cut neither freezes the shell nor loses an edit typed during it, and both resync",
    "presence: user1 leaves and user2's roster and marks clear",
    "sync: a fresh session reopens the document after both original sessions disconnect",
]


def valid_verdict(rows, language, generation):
    if not isinstance(rows, list) or not rows or any(not isinstance(row, dict) or row.get("pass") is not True for row in rows):
        return False
    steps = [row.get("step") for row in rows]
    if any(steps.count(f"{language}: {step}") != 1 for step in REQUIRED):
        return False
    row = rows[steps.index(f"{language}: {REQUIRED[3]}")]
    return isinstance(row.get("evidence"), dict) and row["evidence"].get("generationId") == generation


def stable_prefix(initial, current):
    return current.startswith(initial)


def has_ready_marker(current):
    return current.startswith(MARKER) or b"\n" + MARKER in current or b"\r" + MARKER in current


def output(stage, ok):
    print(json.dumps({"schema": "semio.sourcing.hub-continuation/v1", "stage": stage, "ok": ok}), flush=True)


def ps(pid, field):
    result = subprocess.run(["ps", "-p", str(pid), "-o", field + "="], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=5, check=True)
    return result.stdout.decode().strip()


def descendant(pid, owner_pid=OWNER_PID):
    seen = set()
    while pid > 1 and pid not in seen:
        if pid == owner_pid:
            return True
        seen.add(pid)
        pid = int(ps(pid, "ppid"))
    return False


def process_executable(pid):
    if sys.platform == "darwin":
        library = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
        buffer = ctypes.create_string_buffer(4096)
        if library.proc_pidpath(pid, buffer, len(buffer)) <= 0:
            raise OSError("process executable unavailable")
        path = Path(os.fsdecode(buffer.value))
    elif sys.platform.startswith("linux"):
        path = Path(os.readlink(f"/proc/{pid}/exe"))
    else:
        raise OSError("process executable inspection unavailable")
    if not path.is_absolute() or path.name != "os-hub" or not path.is_file() or not os.access(path, os.X_OK):
        raise ValueError("native hub executable refused")
    path = path.resolve(strict=True)
    stat = path.stat()
    return str(path), stat.st_dev, stat.st_ino


def listener_identity(owner_pid):
    result = subprocess.run(["lsof", "-nP", "-t", "-iTCP:8789", "-sTCP:LISTEN"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=5, check=True)
    ids = {int(line) for line in result.stdout.splitlines()}
    if len(ids) != 1:
        raise ValueError("listener count refused")
    pid = ids.pop()
    if not descendant(pid, owner_pid):
        raise ValueError("listener ancestry refused")
    return (pid, ps(pid, "lstart"), *process_executable(pid))


def read_log(path=OWNER_LOG, extent=None):
    with path.open("rb") as stream:
        info = os.fstat(stream.fileno())
        if info.st_size > MAXIMUM_LOG_BYTES:
            raise ValueError("owner log too large")
        data = stream.read(MAXIMUM_LOG_BYTES + 1 if extent is None else extent)
    if len(data) > MAXIMUM_LOG_BYTES:
        raise ValueError("owner log too large")
    return (info.st_dev, info.st_ino), data


def configuration(args):
    if args == ["--run"]:
        return ("hub-continuation-attempt", OWNER_LOG, GENERATED / "presence-live.pid", GENERATED / "presence-live.exit", OWNER_BIRTH, OWNER_PID)
    if len(args) != 6 or args[0] != "--run" or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,63}", args[1]):
        raise ValueError("invalid continuation arguments")
    paths = [Path(arg).resolve() for arg in args[2:5]]
    if any(not path.is_relative_to(GENERATED.resolve()) for path in paths) or len(set(paths)) != 3:
        raise ValueError("owner paths refused")
    birth = args[5]
    if not re.fullmatch(r"[A-Za-z]{3} [A-Za-z]{3} [ 0-9][0-9] [0-9]{2}:[0-9]{2}:[0-9]{2} [0-9]{4}", birth):
        raise ValueError("owner birth refused")
    pid = int(paths[1].read_text().strip())
    if pid <= 1:
        raise ValueError("owner pid refused")
    return args[1], *paths, birth, pid


def execute(args, env, custody, timeout, capture=False):
    sink = tempfile.TemporaryFile(dir=env["TMPDIR"]) if capture else None
    process = subprocess.Popen(args, cwd=ROOT, env=env, stdin=subprocess.DEVNULL, stdout=sink if capture else subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    deadline = time.monotonic() + timeout
    try:
        while process.poll() is None:
            if time.monotonic() >= deadline or not custody(True):
                raise RuntimeError("custody or deadline")
            time.sleep(1)
        if process.returncode != 0 or not custody(True):
            raise RuntimeError("command refused")
        if capture:
            sink.seek(0)
            return sink.read(1024 * 1024)
        return b""
    finally:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        if sink:
            sink.close()


def main():
    os.umask(0o077)
    name, owner_log, pid_marker, exit_marker, owner_birth, owner_pid = configuration(sys.argv[1:])
    attempt = GENERATED / name
    attempt.mkdir(mode=0o700)
    (attempt / "tmp").mkdir(mode=0o700)
    identity, initial = read_log(owner_log)
    owned_listener = None
    def owns(log_identity, contents, listener):
        return (
            log_identity == identity
            and stable_prefix(initial, contents)
            and pid_marker.read_text().strip() == str(owner_pid)
            and not exit_marker.exists()
            and ps(owner_pid, "lstart") == owner_birth
            and (not listener or (owned_listener is not None and listener_identity(owner_pid) == owned_listener))
        )

    def custody(listener=False):
        try:
            log_identity, prefix = read_log(owner_log, len(initial))
            return owns(log_identity, prefix, listener)
        except Exception:
            return False

    deadline = time.monotonic() + 7200
    while time.monotonic() < deadline:
        log_identity, current = read_log(owner_log)
        if not owns(log_identity, current, False):
            raise RuntimeError("owner stopped")
        if has_ready_marker(current):
            break
        time.sleep(5)
    else:
        raise TimeoutError("owner readiness timed out")
    owned_listener = listener_identity(owner_pid)
    if not custody(True):
        raise RuntimeError("listener not owned")
    matches = re.findall(rb"admin capability in (.+)$", current, re.MULTILINE)
    if len(matches) != 1:
        raise ValueError("owner data root missing")
    data_root = os.fsdecode(matches[0].strip())
    data_root = str(Path(data_root).parent)
    if not os.path.isabs(data_root):
        raise ValueError("owner data root not absolute")
    env = dict(os.environ, S_PRESENCE_HUB_DATA=data_root, S_OS_HUB_BIN=owned_listener[2], S_PRESENCE_PRESTARTED="1", S_PRESENCE_OUTPUT_DIR=str(attempt), S_PRESENCE_DATA_DIR=str(attempt / "data"), S_PRESENCE_VITE_CACHE_DIR=str(attempt / "vite"), TMPDIR=str(attempt / "tmp"))
    proof = json.loads(execute(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "hub-acceptance.ts")], env, custody, 150, True))
    generation = proof.get("generationId")
    if proof.get("ok") is not True or not isinstance(generation, str) or not re.fullmatch("[0-9a-f]{64}", generation):
        raise ValueError("catalog refused")
    keys = ("schema", "ok", "generationId", "selectedRoots", "verifiedSourcingExtensionClaims", "missingSourcingExtensionClaims", "verifiedModules", "authentication", "signature")
    with (attempt / "catalog.json").open("x") as receipt:
        json.dump({key: proof[key] for key in keys}, receipt)
    output("catalog", True)
    execute(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "presence-live-users.ts"), str(owner_log)], env, custody, 120)
    output("users", True)
    command = 'import subprocess,sys; sys.exit(subprocess.call(["sh",sys.argv[1],"en","de"], timeout=3600))'
    execute(["repo", "tools", "exec", "--light", "python", "--", "-c", command, str(HERE / "presence-live.sh")], env, custody, 3610)
    for language in ("en", "de"):
        rows = json.loads((attempt / ("presence-live-" + language) / "collaboration.json").read_text())
        if not valid_verdict(rows, language, generation):
            raise ValueError("journey refused")
    output("bilingual", True)


if __name__ == "__main__":
    lock = GENERATED / "hub-continuation-lock"
    acquired = False
    try:
        def interrupted(_signal, _frame):
            raise RuntimeError("interrupted")
        signal.signal(signal.SIGTERM, interrupted)
        signal.signal(signal.SIGINT, interrupted)
        configuration(sys.argv[1:])
        lock.mkdir(mode=0o700)
        acquired = True
        main()
    except Exception:
        output("refused", False)
        sys.exit(1)
    finally:
        if acquired:
            lock.rmdir()
