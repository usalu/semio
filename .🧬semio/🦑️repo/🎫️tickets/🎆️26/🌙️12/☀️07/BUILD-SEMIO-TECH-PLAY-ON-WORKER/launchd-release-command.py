"""🛰️ Launch and observe the native release as a sibling macOS service."""
import contextlib
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import time

LAUNCHCTL = "/bin/launchctl"
COMMAND_LABEL = "tech.semio.worker.play-release.command"
CHUNK_BYTES = 1024 * 1024


def job_status(target):
    out = subprocess.check_output([LAUNCHCTL, "print", target], text=True, timeout=10)
    def field(name):
        value = re.search(rf"^\t{re.escape(name)} = (.*)$", out, re.MULTILINE)
        return value[1] if value else None
    pid, runs = field("pid"), field("runs")
    if runs is None:
        raise RuntimeError("launchd did not report an invocation count")
    status = re.fullmatch(r"(-?\d+)(?:: .+)?", field("last exit code") or "")
    code = int(status[1]) if status else None
    if code is None:
        terminating = field("last terminating signal") or ""
        signal = re.search(r": (\d+)$", terminating)
        if signal:
            code = 128 + int(signal[1])
    return int(runs), int(pid) if pid else None, field("state"), code


class LaunchdCommand:
    def __init__(self, target, pid, runs, output, offset, attempt_log, cwd, argv):
        self.target = target
        self.pid = pid
        self.runs = runs
        self.output = output
        self.offset = offset
        self.attempt_log = attempt_log
        self.cwd = Path(cwd)
        self.argv = argv
        self.run_id = None
        self.scan_tail = b""

    def _copy(self):
        with contextlib.suppress(FileNotFoundError):
            with self.output.open("rb") as source:
                source.seek(self.offset)
                while chunk := source.read(CHUNK_BYTES):
                    self.attempt_log.write(chunk)
                    if self.run_id is None:
                        sample = self.scan_tail + chunk
                        match = re.search(rb"(?:^|\n)Run (\d{8}T\d{9}Z-" + str(self.pid).encode() + rb"-[a-z0-9]+):", sample)
                        if match:
                            self.run_id = match[1].decode()
                        self.scan_tail = sample[-128:]
                    self.offset += len(chunk)

    def wait(self):
        while True:
            self._copy()
            runs, pid, phase, code = job_status(self.target)
            if runs != self.runs or pid not in (None, self.pid):
                raise RuntimeError("The launchd release invocation changed")
            if phase == "not running" and pid is None:
                self._copy()
                if code is None:
                    raise RuntimeError("launchd ended the release without a terminal status")
                if code == 0:
                    self._verify_native_success()
                return code
            time.sleep(2)


    def _verify_native_success(self):
        if self.run_id is None:
            raise RuntimeError("The launchd release finished without a native run record")
        record = json.loads((self.cwd / ".cache/f/runs" / self.run_id / "run.json").read_bytes())
        command = "repo " + " ".join(self.argv[1:])
        if record.get("pid") != self.pid or record.get("command") != command or record.get("state") != "finished" or record.get("exitCode") != 0:
            raise RuntimeError("The native run record did not verify release success")


def spawn_release_command(argv, *, cwd, stdin, stdout, stderr, shell):
    attempt_log = stdout
    home = Path.home()
    target = f"gui/{os.getuid()}/{COMMAND_LABEL}"
    installed = home / "Library/LaunchAgents" / (COMMAND_LABEL + ".plist")
    config = plistlib.loads(installed.read_bytes())
    identity = home / ".local/share/semio/launcher/bin/repo"
    bridge = Path(__file__).with_name("exec-release-command.ts")
    expected = [str(identity), str(bridge), *argv]
    if config["ProgramArguments"] != expected or config["WorkingDirectory"] != cwd or config["RunAtLoad"] or config["KeepAlive"]:
        raise RuntimeError("The installed launchd command differs from this release")
    output = Path(config["StandardOutPath"])
    if str(output) != config["StandardErrorPath"] or output.parent != Path(attempt_log.name).parent:
        raise RuntimeError("The launchd command log does not belong to this release")
    for attempt in range(16):
        try:
            runs, pid, phase, _code = job_status(target)
            break
        except subprocess.CalledProcessError:
            if attempt == 15:
                raise
            time.sleep(2)
    if pid is not None or phase != "not running":
        raise RuntimeError("The native release command is already active")
    offset = output.stat().st_size if output.exists() else 0
    reply = subprocess.check_output([LAUNCHCTL, "kickstart", "-p", target], text=True, timeout=30)
    match = re.search(r"(?:^|[\s:])(\d+)\s*$", reply)
    if not match:
        raise RuntimeError("launchd did not return the native release PID")
    return LaunchdCommand(target, int(match[1]), runs + 1, output, offset, attempt_log, cwd, argv)
