from pathlib import Path
import importlib.util
import hashlib
import os
import re
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET / "🗑️generated"
NAME = "sourcing-dev-after-contained-retry-2026-12-05-0140"
OLD = "sourcing-dev-after-driver-repair-2026-12-04-2355"
PREFIX = ROOT / NAME
LOG = ROOT / "handoff-recovery-custody/journey.log"
OUTS = [ROOT / "functional-journeys-contained-retry-0140", ROOT / "functional-journeys-contained-retry-0140-successor"]
NEW_OUT = ROOT / "functional-journeys-contained-retry-0140-next"
TIMEOUT = "Handoff stopped: RuntimeError: Timed out waiting for authenticated startup"


def decision(incumbent, old_empty, shadow_empty, hub_marker, chain):
    if incumbent not in ("live", "timeout") or not all((old_empty, shadow_empty, hub_marker, chain)):
        return "abort"
    return "run" if incumbent == "timeout" else "wait"


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def empty(path):
    return path.is_dir() and not any(path.iterdir())


def parent(pid):
    result = subprocess.run(["ps", "-p", str(pid), "-o", "ppid="], capture_output=True, text=True, check=True)
    return int(result.stdout.strip())


def absent(pid):
    try:
        os.kill(pid, 0)
        return False
    except ProcessLookupError:
        return True


def target_authority(marker, pid, reverse_live, restart_parent, restart_grandparent):
    if marker is not None:
        return "target" if marker == pid else "abort"
    return "pending" if reverse_live and restart_parent and restart_grandparent else "abort"


def relay(child, launcher):
    def sockets(pid):
        result = subprocess.run(["lsof", "-a", "-p", str(pid), "-U"], capture_output=True, text=True, check=True)
        pattern = r"^\S+\s+\d+\s+\S+\s+(\d+)[urw]\s+unix\s+(0x[0-9a-f]+)\s+\S+\s+->(0x[0-9a-f]+)$"
        return {int(m[1]): (m[2], m[3]) for line in result.stdout.splitlines() if (m := re.match(pattern, line, re.I))}
    c, p = sockets(child), sockets(launcher)
    return all(c.get(fd) and p.get(peer) == c[fd][::-1] for fd, peer in ((1, 6), (2, 8)))


def main():
    for path, digest in ((ROOT / "handoff-recovery.py", "68c0d577a574538fb4ac80c64a0bb51c397060dbd0ab9a96daadd66dfe94d349"), (TICKET / "functional-journey-handoff.py", "e857f6027a4873bc9c90c77a03641df7e8a373603a12ca4949bf7a2ade753076")):
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise RuntimeError("Authenticated watch implementation changed")
    recovery = load(ROOT / "handoff-recovery.py", "recovery")
    journey = load(TICKET / "functional-journey-handoff.py", "journey")
    owner = recovery.identity(94248)
    launcher = recovery.identity(94245)
    reverse = recovery.identity(60667)
    reverse_launcher = recovery.identity(60660)
    hub = recovery.identity(80444)
    owner_suffix = str(ROOT / "handoff-recovery.py") + " --journey"
    reverse_suffix = f"{ROOT / 'wait-sourcing-after-hub.py'} 80444 {OLD} {NAME} 93650 93651 93652"
    if not owner or owner[0] != "Sat Dec 5 05:30:02 2026" or not owner[1].endswith(owner_suffix):
        raise RuntimeError("Incumbent identity is not the authenticated observer")
    if not launcher or launcher[0] != "Sat Dec 5 05:30:02 2026" or not launcher[1].endswith("repo tools exec --light python -- " + owner_suffix) or parent(94248) != 94245:
        raise RuntimeError("Incumbent launcher identity changed")
    if not reverse or reverse[0] != "Sat Dec 5 07:36:48 2026" or not reverse[1].endswith(reverse_suffix):
        raise RuntimeError("Authorized reverse waiter is not live")
    if not reverse_launcher or reverse_launcher[0] != "Sat Dec 5 07:36:47 2026" or not reverse_launcher[1].endswith("repo tools exec --light python -- " + reverse_suffix) or parent(60667) != 60660:
        raise RuntimeError("Authorized reverse launcher changed")
    if not hub or hub[0] != "Sat Dec 5 01:35:25 2026" or not hub[1].endswith(str(ROOT / "supervise-hub-from-current-tree.py")):
        raise RuntimeError("Authorized Hub owner is not live")
    if not recovery.owns_log(94245, LOG) or not relay(94248, 94245) or LOG.read_text().splitlines() != ["Claimed isolated handoff output"]:
        raise RuntimeError("Incumbent log custody cannot be authenticated")
    stamp = LOG.stat().st_dev, LOG.stat().st_ino
    if not absent(99214):
        raise RuntimeError("Original observer still exists")
    if recovery.target_exists(include_shadow=False) or NEW_OUT.exists():
        raise RuntimeError("Target or receipts precede successor claim")
    if (ROOT / "presence-live.pid").read_text().strip() != "80444" or not all(map(empty, OUTS)):
        raise RuntimeError("Hub or runner output custody changed")
    output_stamps = [(p.stat().st_dev, p.stat().st_ino) for p in OUTS]
    if (PREFIX.with_suffix(".authorized")).read_text().strip() != "component-cargo-recovery-verified-v1":
        raise RuntimeError("Target authorization changed")

    drained_at = None
    claimed_stamp = None
    last_relay_check = time.monotonic()
    last_chain = None

    def check(force=False):
        nonlocal drained_at, last_relay_check, last_chain
        if not absent(99214) or any(not empty(p) or (p.stat().st_dev, p.stat().st_ino) != stamp for p, stamp in zip(OUTS, output_stamps)):
            raise RuntimeError("Original observer or runner output custody changed")
        if claimed_stamp is not None and (not empty(NEW_OUT) or (NEW_OUT.stat().st_dev, NEW_OUT.stat().st_ino) != claimed_stamp):
            raise RuntimeError("Successor output custody changed")
        current_owner, current_launcher = recovery.identity(94248), recovery.identity(94245)
        if (current_owner is None and not absent(94248)) or (current_launcher is None and not absent(94245)):
            raise RuntimeError("Incumbent process absence cannot be verified")
        if current_owner not in (None, owner) or current_launcher not in (None, launcher) or (LOG.stat().st_dev, LOG.stat().st_ino) != stamp:
            raise RuntimeError("Incumbent identity or log changed")
        if current_owner == owner:
            if current_launcher != launcher or parent(94248) != 94245 or not recovery.owns_log(94245, LOG):
                raise RuntimeError("Incumbent relay custody changed")
            if force or time.monotonic() - last_relay_check >= 30:
                if not relay(94248, 94245):
                    raise RuntimeError("Incumbent relay sockets changed")
                last_relay_check = time.monotonic()
            status = "live"
        elif current_launcher == launcher:
            if not recovery.owns_log(94245, LOG):
                raise RuntimeError("Incumbent launcher log custody changed")
            drained_at = drained_at or time.monotonic()
            if time.monotonic() - drained_at > 30:
                raise RuntimeError("Incumbent launcher did not finish draining")
            status = "live"
        else:
            status = "timeout" if LOG.read_text().splitlines() == ["Claimed isolated handoff output", TIMEOUT] else "failed"
            if (LOG.stat().st_dev, LOG.stat().st_ino) != stamp:
                raise RuntimeError("Incumbent log changed while reading")
        rows = journey.processes()
        if any(cmd.endswith(str(TICKET / "functional-journey-handoff.py")) for cmd in rows.values()):
            raise RuntimeError("Original observer is live")
        shadows = {pid for pid, cmd in rows.items() if cmd.endswith(owner_suffix) and "repo tools exec --light" not in cmd}
        if shadows not in (set(), {94248}):
            raise RuntimeError("Duplicate incumbent observer")
        waiters = {pid for pid, cmd in rows.items() if str(ROOT / "wait-sourcing-after-hub.py") in cmd and NAME in cmd and "repo tools exec --light" not in cmd}
        launchers = {pid: cmd for pid, cmd in rows.items() if "relaunch-sourcing-serial.py" in cmd and str(PREFIX) in cmd}
        current_reverse = recovery.identity(60667)
        current_reverse_launcher = recovery.identity(60660)
        chain = (current_reverse, tuple(sorted(launchers)))
        if last_chain is not None and chain != last_chain and current_owner == owner:
            if not relay(94248, 94245):
                raise RuntimeError("Incumbent relay sockets changed at transition")
            last_relay_check = time.monotonic()
        last_chain = chain
        if current_reverse_launcher not in (None, reverse_launcher) or (current_reverse == reverse and (current_reverse_launcher != reverse_launcher or parent(60667) != 60660)):
            raise RuntimeError("Reverse launcher identity changed")
        if current_reverse not in (None, reverse) or waiters not in (set(), {60667}) or len(launchers) > 1:
            raise RuntimeError("Reverse or target ownership changed")
        if current_reverse is None and waiters:
            raise RuntimeError("Reverse ownership is ambiguous")
        target = False
        if launchers:
            pid_path = PREFIX.with_suffix(".pid")
            pid = next(iter(launchers))
            marker = journey.pid_file(pid_path) if pid_path.is_file() else None
            restart_parent = restart_grandparent = False
            if marker is None:
                ancestor = parent(pid)
                restart_parent = rows.get(ancestor, "").endswith(f"{ROOT / 'restart-failed-sourcing.py'} {OLD} {NAME} 93650 93651 93652")
                restart_grandparent = parent(ancestor) == 60667
            authority = target_authority(marker, pid, current_reverse == reverse, restart_parent, restart_grandparent)
            if authority == "abort":
                raise RuntimeError("Target launch ownership is ambiguous")
            target = authority == "target"
        if recovery.identity(80444) not in (None, hub):
            raise RuntimeError("Hub identity changed")
        authorized = (PREFIX.with_suffix(".authorized")).read_text().strip() == "component-cargo-recovery-verified-v1"
        action = decision(status, empty(OUTS[0]), empty(OUTS[1]), (ROOT / "presence-live.pid").read_text().strip() == "80444" and authorized, current_reverse == reverse or target)
        if action == "abort":
            raise RuntimeError("Observer chain or runner custody changed")
        return action

    source = (TICKET / "functional-journey-handoff.py").read_text()
    if hashlib.sha256(source.encode()).hexdigest() != "e857f6027a4873bc9c90c77a03641df7e8a373603a12ca4949bf7a2ade753076":
        raise RuntimeError("Journey watch changed before loading")
    needle = "    deadline = time.monotonic() + 21600\n    observed = None\n    while time.monotonic() < deadline:"
    if source.count(needle) != 1:
        raise RuntimeError("Journey watch no longer has the expected deadline")
    source = source.replace(needle, "    observed = None\n    while continuation():", 1)
    claim = "    OUT.mkdir(exist_ok=False)"
    if source.count(claim) != 1:
        raise RuntimeError("Journey output claim changed")
    source = source.replace(claim, "    claim_output()", 1)
    def claim_output():
        nonlocal claimed_stamp
        if journey.HTTP.exists() or journey.BROWSER.exists():
            raise RuntimeError("Readiness receipt precedes output claim")
        NEW_OUT.mkdir(exist_ok=False)
        claimed_stamp = NEW_OUT.stat().st_dev, NEW_OUT.stat().st_ino
        if journey.HTTP.exists() or journey.BROWSER.exists():
            raise RuntimeError("Readiness receipt raced output claim")
    journey.claim_output = claim_output
    journey.continuation = lambda: bool(check())
    exec(compile(source, str(TICKET / "functional-journey-handoff.py"), "exec"), journey.__dict__)
    journey.OUT = NEW_OUT
    check()
    return journey.watch(gate=lambda: check(force=True) == "run")


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
        print(f"Successor stopped: {type(error).__name__}: {error}", flush=True)
        raise SystemExit(1)
