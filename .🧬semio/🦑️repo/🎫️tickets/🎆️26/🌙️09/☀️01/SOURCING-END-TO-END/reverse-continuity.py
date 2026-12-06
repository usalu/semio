from pathlib import Path
import hashlib
import importlib.util
import json
import os
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET / "🗑️generated"
WORKSPACE = next(p for p in TICKET.parents if (p / ".🧬semio").is_dir())
NAME = "sourcing-dev-after-contained-retry-2026-12-05-0140"
OLD = "sourcing-dev-after-driver-repair-2026-12-04-2355"
PREFIX = ROOT / NAME
ARGS = ["80444", OLD, NAME, "93650", "93651", "93652"]
REVERSE_LOG = ROOT / "handoff-recovery-custody/reverse.log"
JOURNEY_LOG = ROOT / "functional-journey-observer-next.log"
CUSTODY = ROOT / "reverse-continuity-custody"
OUT = ROOT / "functional-journeys-contained-retry-0140-continuity"
OUTPUTS = [ROOT / ("functional-journeys-contained-retry-0140" + suffix) for suffix in ("", "-successor", "-next")]
TIMEOUT = "Timed out waiting for the Hub owner and validated Sourcing repair"
STOP = "Successor stopped: RuntimeError: "
JOURNEY_STOPS = {STOP + suffix for suffix in ("Observer chain or runner custody changed", "Reverse ownership is ambiguous", "Reverse launcher identity changed", "Reverse or target ownership changed")}
JOURNEY_STOPS.add("Successor stopped: CalledProcessError: Command '['ps', '-p', '60667', '-o', 'ppid=']' returned non-zero exit status 1.")
HASHES = {
    TICKET / "observer-successor.py": "39eecc59b1b944d179da9678c0c2577c1df219e65ac42961af5ae74717e4dacc",
    TICKET / "functional-journey-handoff.py": "e857f6027a4873bc9c90c77a03641df7e8a373603a12ca4949bf7a2ade753076",
    ROOT / "handoff-recovery.py": "68c0d577a574538fb4ac80c64a0bb51c397060dbd0ab9a96daadd66dfe94d349",
    ROOT / "wait-sourcing-after-hub.py": "c2b8c6a0803595501aa8c0e512171e47605050f0d1919287076aea09543f8a98",
    ROOT / "restart-failed-sourcing.py": "69df4b6779776b412919abab557e7b43901b46a4c320f90fe6a2c07a5be0be3e",
    ROOT / "relaunch-sourcing-serial.py": "3e6557a37a2819a5b592468ad4ec29b7db73d0d605c7675ecc80ee1add501b54",
    ROOT / "check-sourcing-dev-http.py": "69f212ae3db6bfd7ceffefd08b47cb050a3bb3965fb7a01b7890befa07ed4d29",
    ROOT / "wait-sourcing-browser-ready.py": "5c122babd1aa2720dea63defb369634984e063c28588cc68d71bb9736f5d067d",
    TICKET / "run-all-journeys.sh": "de780cc63e49cc3bc901070240e385aba1addd5b128dd25e7ba4caa72ab054ed",
    TICKET / "reverse-waiter-barrier.py": "066b948e67efe59c5b566929bc100c2bc9f6229e3b0bbbe4ab84ae06fd6f5775",
}


def decision(reverse, journey, clean, claimed, launched):
    if not clean or not claimed:
        return "abort"
    if not launched and reverse == "live" and journey in ("live", "stopped"):
        return "wait"
    if reverse == "timeout" and journey == "live" and not launched:
        return "wait"
    if reverse == "timeout" and journey == "stopped":
        return "wait" if launched else "launch"
    return "abort"


def launch_evidence(lines, markers):
    records = []
    for line in lines:
        try:
            value = json.loads(line)
        except ValueError:
            continue
        if isinstance(value, dict) and set(value) == {"dev", "http", "browser"}:
            records.append(value)
    return len(records) == 1 and all(type(records[0][key]) is int and records[0][key] > 0 and records[0][key] == markers.get(key) for key in ("dev", "http", "browser"))


def ready_for_release(contents, pid, coordinator, child, launcher, custody, relay, target_clear):
    return contents == f"{pid} {coordinator}\n" and all((child, launcher, custody, relay, target_clear))


def publish_release(custody, contents):
    staging = custody / "release-staged"
    with staging.open("x") as output:
        output.write(contents)
        output.flush()
        os.fsync(output.fileno())
    os.link(staging, custody / "release")


def launch_proof_state(proven, launcher_drained):
    return "ready" if proven else ("abort" if launcher_drained else "wait")


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def stamp(path):
    st = path.stat()
    return st.st_dev, st.st_ino


def empty(path, identity):
    return path.is_dir() and stamp(path) == identity and not any(path.iterdir())


def inventory():
    result = subprocess.run(["ps", "-axo", "pid=,ppid=,stat=,command="], capture_output=True, text=True, check=True)
    rows = {}
    for line in result.stdout.splitlines():
        parts = line.strip().split(None, 3)
        if len(parts) == 4 and parts[0].isdigit() and parts[1].isdigit() and not parts[2].startswith("Z"):
            rows[int(parts[0])] = (int(parts[1]), parts[3])
    return rows


def zombie(pid):
    result = subprocess.run(["ps", "-p", str(pid), "-o", "stat="], capture_output=True, text=True, check=False)
    return result.returncode == 0 and result.stdout.strip().startswith("Z")


class Incumbent:
    def __init__(self, recovery, observer, child, launcher, log, start, launcher_start, suffix, initial):
        self.recovery, self.observer = recovery, observer
        self.child, self.launcher, self.log = child, launcher, log
        self.child_id, self.launcher_id = recovery.identity(child), recovery.identity(launcher)
        if not self.child_id or self.child_id[0] != start or not self.child_id[1].endswith(suffix):
            raise RuntimeError("Incumbent child identity changed")
        if not self.launcher_id or self.launcher_id[0] != launcher_start or not self.launcher_id[1].endswith("repo tools exec --light python -- " + suffix):
            raise RuntimeError("Incumbent launcher identity changed")
        if observer.parent(child) != launcher or not recovery.owns_log(launcher, log) or not observer.relay(child, launcher):
            raise RuntimeError("Incumbent relay custody changed")
        self.stamp = stamp(log)
        if log.read_text().splitlines() != initial or stamp(log) != self.stamp:
            raise RuntimeError("Incumbent log state changed")
        self.drain = None
        self.last_relay = time.monotonic()

    def sample(self, final, force=False):
        child, launcher = self.recovery.identity(self.child), self.recovery.identity(self.launcher)
        if child not in (None, self.child_id) or launcher not in (None, self.launcher_id) or stamp(self.log) != self.stamp:
            raise RuntimeError("Incumbent identity or log changed")
        unresolved = [pid for pid, identity in ((self.child, child), (self.launcher, launcher)) if identity is None and not self.observer.absent(pid)]
        if unresolved:
            if not all(zombie(pid) for pid in unresolved):
                raise RuntimeError("Incumbent absence cannot be verified")
            self.drain = self.drain or time.monotonic()
            if time.monotonic() - self.drain > 30:
                raise RuntimeError("Incumbent zombie did not clear")
            return "live"
        if child == self.child_id:
            if launcher != self.launcher_id or self.observer.parent(self.child) != self.launcher or not self.recovery.owns_log(self.launcher, self.log):
                raise RuntimeError("Incumbent relay changed")
            if force or time.monotonic() - self.last_relay >= 30:
                if not self.observer.relay(self.child, self.launcher):
                    raise RuntimeError("Incumbent relay sockets changed")
                self.last_relay = time.monotonic()
            return "live"
        if launcher == self.launcher_id:
            if not self.recovery.owns_log(self.launcher, self.log):
                raise RuntimeError("Incumbent relay log changed")
            self.drain = self.drain or time.monotonic()
            if time.monotonic() - self.drain > 30:
                raise RuntimeError("Incumbent relay did not drain")
            return "live"
        lines = self.log.read_text().splitlines()
        if stamp(self.log) != self.stamp or lines not in final:
            return "failed"
        return "terminal"


def main():
    for path, digest in HASHES.items():
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise RuntimeError("Authorized implementation changed")
    recovery = load(ROOT / "handoff-recovery.py", "recovery_continuity")
    observer = load(TICKET / "observer-successor.py", "observer_continuity")
    journey = load(TICKET / "functional-journey-handoff.py", "journey_continuity")
    reverse_suffix = str(ROOT / "wait-sourcing-after-hub.py") + " " + " ".join(ARGS)
    barrier_suffix = "-B " + str(TICKET / "reverse-waiter-barrier.py") + " " + str(os.getpid())
    journey_suffix = "-B " + str(TICKET / "observer-successor.py")
    reverse = Incumbent(recovery, observer, 60667, 60660, REVERSE_LOG, "Sat Dec 5 07:36:48 2026", "Sat Dec 5 07:36:47 2026", reverse_suffix, [])
    old_journey = Incumbent(recovery, observer, 82812, 82795, JOURNEY_LOG, "Sat Dec 5 09:25:02 2026", "Sat Dec 5 09:25:02 2026", journey_suffix, ["Claimed isolated handoff output"])
    hub = recovery.identity(80444)
    if not hub or hub[0] != "Sat Dec 5 01:35:25 2026" or not hub[1].endswith(str(ROOT / "supervise-hub-from-current-tree.py")):
        raise RuntimeError("Hub identity changed")
    old_stamps = [stamp(p) for p in OUTPUTS]
    if not all(empty(p, s) for p, s in zip(OUTPUTS, old_stamps)) or CUSTODY.exists() or OUT.exists():
        raise RuntimeError("Output custody already claimed")
    target_files = [PREFIX.with_suffix(s) for s in (".pid", ".log", ".exit")]
    target_files += [Path(str(PREFIX) + s) for s in ("-http-observer.pid", "-http-observer.log", "-browser-observer.pid", "-browser-observer.log")]
    target_files += [journey.HTTP, journey.BROWSER]
    def no_target():
        return not any(p.exists() for p in target_files)
    rows = inventory()
    waiters = {pid for pid, (_, cmd) in rows.items() if ((str(ROOT / "wait-sourcing-after-hub.py") in cmd and NAME in cmd) or str(TICKET / "reverse-waiter-barrier.py") in cmd) and "repo tools exec --light" not in cmd}
    if not no_target() or waiters != {60667} or (ROOT / "presence-live.pid").read_text().strip() != "80444" or PREFIX.with_suffix(".authorized").read_text().strip() != "component-cargo-recovery-verified-v1":
        raise RuntimeError("Target or receipt precedes claim")
    CUSTODY.mkdir()
    custody_stamp = stamp(CUSTODY)
    OUT.mkdir()
    out_stamp = stamp(OUT)
    if not no_target():
        raise RuntimeError("Target or receipt raced claim")
    print("Claimed continuity shadow output", flush=True)
    launched = None
    new_owner = None
    new_launcher = None
    new_log_stamp = None
    new_last_relay = None
    released = False
    launch_proven = False
    target_owner = None
    launched_at = None
    stop_seen = None

    def check(force=False):
        nonlocal launched, new_owner, new_launcher, new_log_stamp, new_last_relay, released, launch_proven, target_owner, launched_at, stop_seen
        if any(hashlib.sha256(p.read_bytes()).hexdigest() != h for p, h in HASHES.items()):
            raise RuntimeError("Authorized implementation changed during observation")
        clean = all(empty(p, s) for p, s in zip(OUTPUTS, old_stamps)) and stamp(CUSTODY) == custody_stamp and empty(OUT, out_stamp)
        r = reverse.sample([[TIMEOUT]])
        j = old_journey.sample([["Claimed isolated handoff output", line] for line in JOURNEY_STOPS])
        reverse_state = {"live": "live", "terminal": "timeout", "failed": "failed"}[r]
        journey_state = {"live": "live", "terminal": "stopped", "failed": "failed"}[j]
        if journey_state == "stopped" and reverse_state == "live":
            stop_seen = stop_seen or time.monotonic()
            if time.monotonic() - stop_seen > 30:
                raise RuntimeError("Reverse did not finish after journey stopped")
        rows = inventory()
        waiters = {pid: (ppid, cmd) for pid, (ppid, cmd) in rows.items() if ((str(ROOT / "wait-sourcing-after-hub.py") in cmd and NAME in cmd) or str(TICKET / "reverse-waiter-barrier.py") in cmd) and "repo tools exec --light" not in cmd}
        if launched is None and (set(waiters) - {60667} or not no_target()):
            raise RuntimeError("Target or duplicate waiter appeared before renewal")
        if recovery.identity(80444) not in (None, hub) or (ROOT / "presence-live.pid").read_text().strip() != "80444" or PREFIX.with_suffix(".authorized").read_text().strip() != "component-cargo-recovery-verified-v1":
            raise RuntimeError("Hub or target authorization changed")
        action = decision(reverse_state, journey_state, clean, True, launched is not None)
        if action == "abort":
            raise RuntimeError("Incumbents or output custody changed")
        if action == "launch":
            if reverse.sample([[TIMEOUT]], force=True) != "terminal" or old_journey.sample([["Claimed isolated handoff output", line] for line in JOURNEY_STOPS], force=True) != "terminal":
                raise RuntimeError("Incumbent terminal evidence changed")
            if any(hashlib.sha256(p.read_bytes()).hexdigest() != h for p, h in HASHES.items()):
                raise RuntimeError("Authorized implementation changed before renewal")
            final_rows = inventory()
            if not no_target() or stamp(CUSTODY) != custody_stamp or not empty(OUT, out_stamp) or not all(empty(p, s) for p, s in zip(OUTPUTS, old_stamps)) or any(pid in final_rows for pid in (60667, 60660, 82812, 82795)) or any((str(ROOT / "wait-sourcing-after-hub.py") in cmd and NAME in cmd) or str(TICKET / "reverse-waiter-barrier.py") in cmd for _, cmd in final_rows.values()):
                raise RuntimeError("Renewal prelaunch evidence changed")
            with (CUSTODY / "reverse.log").open("xb") as output:
                new_log_stamp = stamp(CUSTODY / "reverse.log")
                env = dict(os.environ, S_SOURCING_DEV_MEMORY_MB="4608", PYTHONDONTWRITEBYTECODE="1", SEMIO_OFFLOAD="never", CARGO_BUILD_JOBS="1", SEMIO_COMPILER_PARALLELISM="1")
                launched = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "reverse-waiter-barrier.py"), str(os.getpid())], cwd=WORKSPACE, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
            launched_at = time.monotonic()
            print(f"Reverse renewal launcher {launched.pid}", flush=True)
        if launched is not None:
            if stamp(CUSTODY / "reverse.log") != new_log_stamp:
                raise RuntimeError("Renewed reverse log changed")
            if not released and (launched.poll() is not None or time.monotonic() - launched_at > 30):
                raise RuntimeError("Renewed reverse did not reach authenticated release")
            candidates = {pid: row for pid, row in waiters.items() if row[0] == launched.pid and row[1].endswith(barrier_suffix)}
            if set(waiters) != set(candidates) or len(candidates) > 1:
                raise RuntimeError("Renewed reverse waiter is ambiguous")
            ready = CUSTODY / "ready"
            barrier_lines = (CUSTODY / "reverse.log").read_text().splitlines()
            barrier_ready = bool(candidates) and barrier_lines[:1] == [f"Barrier ready {next(iter(candidates))}"]
            if candidates and new_owner is None and ready.is_file() and barrier_ready:
                pid = next(iter(candidates))
                new_owner = (pid, recovery.identity(pid))
                new_launcher = recovery.identity(launched.pid)
                correct_launcher = bool(new_launcher and new_launcher[1].endswith("repo tools exec --light python -- " + barrier_suffix))
                if not ready_for_release(ready.read_text(), pid, os.getpid(), bool(new_owner[1]), correct_launcher, recovery.owns_log(launched.pid, CUSTODY / "reverse.log"), observer.relay(pid, launched.pid), no_target()):
                    raise RuntimeError("Renewed reverse relay cannot be authenticated")
                if not no_target() or stamp(CUSTODY / "reverse.log") != new_log_stamp:
                    raise RuntimeError("Target appeared before waiter release")
                publish_release(CUSTODY, f"{pid} {os.getpid()}\n")
                released = True
                new_last_relay = time.monotonic()
            if new_owner and candidates:
                if recovery.identity(new_owner[0]) != new_owner[1] or recovery.identity(launched.pid) != new_launcher or stamp(CUSTODY / "reverse.log") != new_log_stamp or not recovery.owns_log(launched.pid, CUSTODY / "reverse.log"):
                    raise RuntimeError("Renewed reverse custody changed")
                if force or time.monotonic() - new_last_relay >= 30:
                    if not observer.relay(new_owner[0], launched.pid):
                        raise RuntimeError("Renewed reverse relay sockets changed")
                    new_last_relay = time.monotonic()
            target_pid = PREFIX.with_suffix(".pid")
            target = False
            if target_pid.is_file():
                if not released:
                    raise RuntimeError("Target appeared before authenticated release")
                pid = journey.pid_file(target_pid)
                identity = recovery.identity(pid)
                target = pid in rows and identity is not None and identity[1].endswith(str(ROOT / "relaunch-sourcing-serial.py") + " " + str(PREFIX))
                if not target:
                    raise RuntimeError("Renewed target identity changed")
                if target_owner is None:
                    target_owner = (pid, identity)
                elif target_owner != (pid, identity):
                    raise RuntimeError("Renewed target identity changed")
                markers = {"dev": pid}
                for key in ("http", "browser"):
                    path = Path(str(PREFIX) + f"-{key}-observer.pid")
                    if path.is_file():
                        markers[key] = journey.pid_file(path)
                log = CUSTODY / "reverse.log"
                if log.stat().st_size > 1_000_000:
                    raise RuntimeError("Renewed reverse log is unexpectedly large")
                launch_proven = launch_evidence(log.read_text().splitlines(), markers) and stamp(log) == new_log_stamp
                if launch_proof_state(launch_proven, launched.poll() is not None) == "abort":
                    raise RuntimeError("Renewed reverse exited without matching launch evidence")
            if not candidates and not target and (launched.poll() is not None or time.monotonic() - launched_at > 30):
                raise RuntimeError("Renewed reverse or target is not live")
        return True

    source = (TICKET / "functional-journey-handoff.py").read_text()
    if hashlib.sha256(source.encode()).hexdigest() != HASHES[TICKET / "functional-journey-handoff.py"]:
        raise RuntimeError("Journey implementation changed")
    deadline = "    deadline = time.monotonic() + 21600\n    observed = None\n    while time.monotonic() < deadline:"
    claim = "    OUT.mkdir(exist_ok=False)"
    if source.count(deadline) != 1 or source.count(claim) != 1:
        raise RuntimeError("Journey watch structure changed")
    source = source.replace(deadline, "    observed = None\n    while continuation():", 1).replace(claim, "    verify_claim()", 1)
    journey.continuation = check
    journey.verify_claim = lambda: empty(OUT, out_stamp) or (_ for _ in ()).throw(RuntimeError("Shadow output custody changed"))
    exec(compile(source, str(TICKET / "functional-journey-handoff.py"), "exec"), journey.__dict__)
    journey.OUT = OUT
    return journey.watch(gate=lambda: bool(launched) and bool(new_owner) and check(force=True) and launch_proven)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        print(f"Continuity stopped: {type(error).__name__}: {error}", flush=True)
        raise SystemExit(1)
