"""📈️ Observes development progress without rescanning active build logs."""
from datetime import datetime, timezone
from pathlib import Path
import json
import os
import re
import shutil
import sys
import time

OUTPUT = Path(__file__).resolve().parent / "🗑️generated"
ROUTES = ("sourcing-dev-settled-3", "sourcing-dev-settled-4", "sourcing-dev-settled-5", "sourcing-current-ingress-main", "presence-hub-retained-fit", "presence-hub-retained-recovery", "presence-hub-retained-cf")
WORKER = re.compile(rb"\[native-build\] (\d+) unit\(s\) compiled, (\d+) reused")
TIMED_ACTIVITY = re.compile(rb'"resource":"(playground:overlay-[^"]+)","mode":"shared","elapsedMs":([0-9.]+)')

class LogProgress:
    def __init__(self, path):
        self.path = path
        self.identity = None
        self.offset = 0
        self.partial = b""
        self.fields = {}

    def read(self):
        try:
            stream = self.path.open("rb")
        except FileNotFoundError:
            return dict(self.fields)
        with stream:
            info = os.fstat(stream.fileno())
            identity = (info.st_dev, info.st_ino)
            if identity != self.identity or info.st_size < self.offset:
                self.identity, self.offset, self.partial, self.fields = identity, 0, b"", {}
            stream.seek(self.offset)
            lines = (self.partial + stream.read()).split(b"\n")
            self.offset = stream.tell()
            self.partial = lines.pop()
        for line in lines:
            if line.startswith(b'{"reason":"compiler-artifact"'):
                self.fields["cargoArtifactEvents"] = self.fields.get("cargoArtifactEvents", 0) + 1
            if line.startswith(b"[dev-local-hub] ready"):
                self.fields["hubReadySignal"] = True
            if match := WORKER.match(line):
                self.fields["nativeCompiled"], self.fields["nativeReused"] = map(int, match.groups())
            if match := TIMED_ACTIVITY.search(line):
                self.fields[match[1].decode()] = round(float(match[2]))
            if line.startswith(b"[cargo-preparation] "):
                self.fields["recipes"] = self.fields.get("recipes", 0) + 1
        terminal = self.path.with_suffix(".exit")
        if terminal.is_file():
            self.fields["terminalExit"] = int(terminal.read_text().strip())
        return dict(self.fields)

def observe():
    readers = {name: LogProgress(OUTPUT / (name + ".log")) for name in ROUTES}
    deadline = time.monotonic() + 3 * 3600
    destination = OUTPUT / "active-sourcing-progress.json"
    temporary = destination.with_suffix(".partial")
    while OUTPUT.is_dir():
        report = {"observedAt": datetime.now(timezone.utc).isoformat(), "availableBytes": shutil.disk_usage(OUTPUT).free}
        report["owners"] = {name: reader.read() for name, reader in readers.items()}
        report["browserReceipts"] = {name: sorted(p.name for p in (OUTPUT / name).glob("*.json")) for name in ("a-r10", "a-r12", "a-r13", "a-r14")}
        with temporary.open("w") as stream:
            json.dump(report, stream, indent=2)
            stream.write("\n")
        temporary.replace(destination)
        if "--once" in sys.argv or time.monotonic() >= deadline:
            return
        time.sleep(10)

if __name__ == "__main__":
    observe()
