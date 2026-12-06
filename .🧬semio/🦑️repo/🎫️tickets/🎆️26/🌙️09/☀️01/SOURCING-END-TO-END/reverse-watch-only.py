from pathlib import Path
import hashlib
import importlib.util
import json
import os
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET / "🗑️generated"
CUSTODY = ROOT / "reverse-continuity-custody"
LOG = CUSTODY / "reverse.log"
OUT = ROOT / "functional-journeys-contained-retry-0140-watch-only"
PREFIX = ROOT / "sourcing-dev-after-contained-retry-2026-12-05-0140"
START = "Sat Dec 5 13:36:52 2026"
STAMP = (16777234, 230180352)
COORDINATOR_LOG = ROOT / "reverse-continuity-observer.log"
OUTPUTS = {"functional-journeys-contained-retry-0140": 217563676, "functional-journeys-contained-retry-0140-successor": 224957458, "functional-journeys-contained-retry-0140-next": 227898340, "functional-journeys-contained-retry-0140-continuity": 229627424}


def incarnation(expected, current, absent, terminal):
    if terminal:
        return "terminal"
    if current == expected:
        return "live"
    if current is None and absent:
        return "terminal"
    return "abort"


def launch_evidence(lines, markers):
    records = []
    for line in lines:
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if isinstance(row, dict) and set(row) == {"dev", "http", "browser"}:
            records.append(row)
    return len(records) == 1 and all(type(records[0][k]) is int and records[0][k] > 0 and records[0][k] == markers.get(k) for k in ("dev", "http", "browser"))


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def stamp(path):
    s = path.stat()
    return s.st_dev, s.st_ino


def main():
    if hashlib.sha256((TICKET / "reverse-continuity.py").read_bytes()).hexdigest() != "8479785eebc68175d4bf1eb80b40dc53c879c7ce8f8cf9ce98cc8eec0ab45ca8":
        raise RuntimeError("Continuity implementation changed")
    continuity = load(TICKET / "reverse-continuity.py", "continuity_watch_only")
    for path, digest in continuity.HASHES.items():
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise RuntimeError("Authorized implementation changed")
    recovery = load(ROOT / "handoff-recovery.py", "recovery_watch_only")
    observer = load(TICKET / "observer-successor.py", "observer_watch_only")
    journey = load(TICKET / "functional-journey-handoff.py", "journey_watch_only")
    relay, waiter = recovery.identity(2310), recovery.identity(2333)
    suffix = "-B " + str(TICKET / "reverse-waiter-barrier.py") + " 12591"
    if not waiter or waiter[0] != START or not waiter[1].endswith(suffix) or not relay or relay[0] != START or not relay[1].endswith("repo tools exec --light python -- " + suffix):
        raise RuntimeError("Renewed process identity changed")
    if observer.parent(2310) != 1 or observer.parent(2333) != 2310 or not observer.relay(2333, 2310) or not recovery.owns_log(2310, LOG):
        raise RuntimeError("Renewed process custody changed")
    expected_terminal = ["Claimed continuity shadow output", "Claimed isolated handoff output", "Reverse renewal launcher 2310", "Continuity stopped: RuntimeError: Incumbent identity or log changed"]
    if stamp(COORDINATOR_LOG) != (16777234, 229627413) or COORDINATOR_LOG.read_text().splitlines() != expected_terminal:
        raise RuntimeError("Prior coordinator terminal evidence changed")
    if stamp(CUSTODY) != (16777234, 229627423) or stamp(LOG) != STAMP or LOG.read_text().splitlines() != ["Barrier ready 2333"]:
        raise RuntimeError("Renewed log or custody changed")
    if stamp(CUSTODY / "ready") != (16777234, 230180355) or stamp(CUSTODY / "release") != (16777234, 230180363) or stamp(CUSTODY / "release-staged") != (16777234, 230180363):
        raise RuntimeError("Barrier record identity changed")
    if any((CUSTODY / p).read_text() != "2333 12591\n" for p in ("ready", "release", "release-staged")):
        raise RuntimeError("Barrier record changed")
    if any(not (ROOT / p).is_dir() or stamp(ROOT / p) != (16777234, inode) or any((ROOT / p).iterdir()) for p, inode in OUTPUTS.items()):
        raise RuntimeError("Prior output custody changed")
    target_files = [PREFIX.with_suffix(s) for s in (".pid", ".log", ".exit")]
    target_files += [Path(str(PREFIX) + s) for s in ("-http-observer.pid", "-http-observer.log", "-browser-observer.pid", "-browser-observer.log")]
    target_files += [journey.HTTP, journey.BROWSER]
    def no_other_watchers():
        scripts = ("functional-journey-handoff.py", "observer-successor.py", "reverse-continuity.py", "reverse-watch-only.py")
        return not any(pid != os.getpid() and "repo tools exec --light" not in cmd and any(str(TICKET / script) in cmd for script in scripts) for pid, (_, cmd) in continuity.inventory().items())
    if not no_other_watchers():
        raise RuntimeError("Another journey watcher is live")
    if OUT.exists() or any(p.exists() for p in target_files):
        raise RuntimeError("Target or output precedes watch claim")
    hub = recovery.identity(80444)
    if not hub or hub[0] != "Sat Dec 5 01:35:25 2026" or not hub[1].endswith(str(ROOT / "supervise-hub-from-current-tree.py")):
        raise RuntimeError("Hub identity changed")
    if (ROOT / "presence-live.pid").read_text().strip() != "80444" or PREFIX.with_suffix(".authorized").read_text().strip() != "component-cargo-recovery-verified-v1":
        raise RuntimeError("Hub or authorization changed")
    OUT.mkdir()
    out_stamp = stamp(OUT)
    if any(p.exists() for p in target_files):
        raise RuntimeError("Target raced watch claim")
    target_identity = None
    terminals = {80444: False, 2310: False, 2333: False}
    drain_at = None
    last_relay = 0
    proof = False

    def check(force=False):
        nonlocal target_identity, drain_at, last_relay, proof
        if hashlib.sha256((TICKET / "reverse-continuity.py").read_bytes()).hexdigest() != "8479785eebc68175d4bf1eb80b40dc53c879c7ce8f8cf9ce98cc8eec0ab45ca8" or not no_other_watchers():
            raise RuntimeError("Continuity implementation or watcher custody changed")
        for path, digest in continuity.HASHES.items():
            if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
                raise RuntimeError("Authorized implementation changed")
        if stamp(OUT) != out_stamp or any(OUT.iterdir()) or stamp(CUSTODY) != (16777234, 229627423) or stamp(LOG) != STAMP:
            raise RuntimeError("Output or reverse custody changed")
        if stamp(COORDINATOR_LOG) != (16777234, 229627413) or COORDINATOR_LOG.read_text().splitlines() != expected_terminal:
            raise RuntimeError("Coordinator terminal evidence changed")
        if any(not (ROOT / p).is_dir() or stamp(ROOT / p) != (16777234, inode) or any((ROOT / p).iterdir()) for p, inode in OUTPUTS.items()):
            raise RuntimeError("Prior output custody changed")
        if any(stamp(CUSTODY / p) != (16777234, inode) or (CUSTODY / p).read_text() != "2333 12591\n" for p, inode in (("ready", 230180355), ("release", 230180363), ("release-staged", 230180363))):
            raise RuntimeError("Barrier evidence changed")
        def owned(pid, expected):
            if terminals[pid]:
                return False
            current = recovery.identity(pid)
            state = incarnation(expected, current, current is None and observer.absent(pid), False)
            if state == "abort":
                raise RuntimeError("Owned process identity or terminal evidence changed")
            terminals[pid] = state == "terminal"
            return state == "live"
        owned(80444, hub)
        if (ROOT / "presence-live.pid").read_text().strip() != "80444" or PREFIX.with_suffix(".authorized").read_text().strip() != "component-cargo-recovery-verified-v1":
            raise RuntimeError("Hub or authorization changed")
        child, launcher = owned(2333, waiter), owned(2310, relay)
        if child and (not launcher or observer.parent(2333) != 2310):
            raise RuntimeError("Reverse relationship changed")
        if launcher and not recovery.owns_log(2310, LOG):
            raise RuntimeError("Reverse log ownership changed")
        if child and (force or time.monotonic() - last_relay >= 30):
            if not observer.relay(2333, 2310):
                raise RuntimeError("Reverse relay changed")
            last_relay = time.monotonic()
        rows = continuity.inventory()
        waiters = {pid for pid, (_, cmd) in rows.items() if ((str(ROOT / "wait-sourcing-after-hub.py") in cmd and continuity.NAME in cmd) or str(TICKET / "reverse-waiter-barrier.py") in cmd) and "repo tools exec --light" not in cmd}
        if waiters != ({2333} if child else set()):
            raise RuntimeError("Reverse waiter is ambiguous")
        if LOG.stat().st_size > 1000000:
            raise RuntimeError("Reverse log exceeds bound")
        lines = LOG.read_text().splitlines()
        if not lines or lines[0] != "Barrier ready 2333" or stamp(LOG) != STAMP:
            raise RuntimeError("Reverse log changed")
        marker = PREFIX.with_suffix(".pid")
        if marker.is_file():
            pid = journey.pid_file(marker)
            ident = recovery.identity(pid)
            if not ident or not ident[1].endswith(str(ROOT / "relaunch-sourcing-serial.py") + " " + str(PREFIX)):
                raise RuntimeError("Target identity changed")
            if target_identity is None:
                target_identity = (pid, ident)
            if target_identity != (pid, ident):
                raise RuntimeError("Target identity changed")
            markers = {"dev": pid}
            for key in ("http", "browser"):
                p = Path(str(PREFIX) + f"-{key}-observer.pid")
                if p.is_file():
                    markers[key] = journey.pid_file(p)
            proof = launch_evidence(lines, markers)
        elif target_identity:
            raise RuntimeError("Target marker disappeared")
        if not child or not launcher:
            drain_at = drain_at or time.monotonic()
            if not proof and time.monotonic() - drain_at > 30:
                raise RuntimeError("Reverse exited without launch proof")
        return proof

    source = (TICKET / "functional-journey-handoff.py").read_text()
    if hashlib.sha256(source.encode()).hexdigest() != continuity.HASHES[TICKET / "functional-journey-handoff.py"]:
        raise RuntimeError("Journey implementation changed")
    deadline = "    deadline = time.monotonic() + 21600\n    observed = None\n    while time.monotonic() < deadline:"
    claim = "    OUT.mkdir(exist_ok=False)"
    if source.count(deadline) != 1 or source.count(claim) != 1:
        raise RuntimeError("Journey structure changed")
    source = source.replace(deadline, "    observed = None\n    while continuation():", 1).replace(claim, "    verify_claim()", 1)
    expires = time.monotonic() + 21600
    def continuation():
        if time.monotonic() >= expires:
            raise RuntimeError("Watch-only timed out")
        check()
        return True
    journey.continuation = continuation
    journey.verify_claim = lambda: stamp(OUT) == out_stamp and not any(OUT.iterdir()) or (_ for _ in ()).throw(RuntimeError("Output custody changed"))
    exec(compile(source, str(TICKET / "functional-journey-handoff.py"), "exec"), journey.__dict__)
    journey.OUT = OUT
    check(force=True)
    return journey.watch(gate=lambda: check(force=True))


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError) as error:
        print(f"Watch-only stopped: {type(error).__name__}: {error}", flush=True)
        raise SystemExit(1)
