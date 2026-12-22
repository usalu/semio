import http.server
import json
import os
import pathlib
import pty
import select
import subprocess
import sys
import tempfile
import termios
import threading
import time

ticket = pathlib.Path(__file__).parent
binary = pathlib.Path(sys.argv[1]).resolve()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
calls = []
call_lock = threading.Lock()
first = threading.Event()
stalled = threading.Event()
last = threading.Event()


class MockDashboard(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        assert self.path.startswith("/api/state")
        with call_lock:
            calls.append(self.path)
            request = len(calls)
        if request == 1:
            first.wait(5)
        elif request == 2:
            stalled.wait(5)
        elif request == 5:
            last.wait(5)
        status = 503 if request == 3 else 200
        fixture = {"error": "temporarily unavailable"} if status == 503 else {
            "nodes": [{"id": "local", "os": "Fixture OS", "cpu": request * 10,
                       "memory": 42, "power": 16, "at": request, "blockers": []}],
            "samples": [{"node": "local", "at":1,"cpu": 10, "memory": 40, "power": 14},
                        {"node": "local", "at":2,"cpu": 20, "memory": 44, "power": 18}],
            "clients": ["codex"],
            "projects": ["fixture"],
        }
        payload = json.dumps(fixture).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        try:
            self.wfile.write(payload)
        except (BrokenPipeError, ConnectionResetError):
            pass


def await_call(number, timeout=3):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        with call_lock:
            if len(calls) >= number:
                return
        time.sleep(0.01)
    raise AssertionError(f"request #{number} not started: {calls}")


class Terminal:
    def __init__(self, base, data, plain=False):
        self.master, self.slave = pty.openpty()
        self.plain = plain
        self.before = termios.tcgetattr(self.slave)
        self.output = bytearray()
        env = os.environ.copy()
        env.pop("NO_COLOR", None)
        env.update({
            "SEMIO_LANGUAGE": "en",
            "SEMIO_DASHBOARD_URL": base,
            "SEMIO_DASHBOARD_TOKEN": "fixture-local-test-token-123",
            "SEMIO_DASHBOARD_DATA": data,
            "SEMIO_DASHBOARD_TERMINAL": "plain" if plain else "enhanced",
            "TERM": "xterm-256color",
        })
        self.process = subprocess.Popen([binary, "tui"], env=env, stdin=self.slave,
                                        stdout=self.slave, stderr=self.slave)

    def send(self, value):
        os.write(self.master, value.encode() if isinstance(value, str) else value)

    def wait(self, needle, timeout=3):
        deadline = time.monotonic() + timeout
        needle = needle.encode()
        while needle not in self.output and time.monotonic() < deadline:
            if select.select([self.master], [], [], max(0, deadline - time.monotonic()))[0]:
                self.output.extend(os.read(self.master, 65536))
        assert needle in self.output, self.output.decode(errors="replace")[-2000:]

    def quit(self):
        self.send("q\n" if self.plain else "q")
        if not self.plain:
            self.wait("\x1b[?1049l")
        assert self.process.wait(timeout=1) == 0
        assert self.before == termios.tcgetattr(self.slave), "terminal settings were not restored"

    def close(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        os.close(self.master)
        os.close(self.slave)


with http.server.ThreadingHTTPServer(("127.0.0.1", 0), MockDashboard) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}"
    with tempfile.TemporaryDirectory(dir=generated) as data:
        terminal = Terminal(base, data)
        try:
            terminal.wait("Refreshing")
            await_call(1)
            terminal.send("L")
            terminal.wait("Übersicht")
            first.set()
            terminal.wait("10.0%")
            terminal.wait("Mittel 15.0%")
            terminal.wait("Max 20.0%")
            terminal.output.clear()
            terminal.send("r")
            terminal.wait("Wird aktualisiert")
            await_call(2)
            terminal.send("p")
            terminal.wait("Pause · r")
            stalled.set()
            terminal.output.clear()
            terminal.send("r")
            terminal.wait("temporarily unavailable")
            await_call(3)
            terminal.wait("40.0%",timeout=9)
            await_call(4)
            terminal.send("t\x15100\r")
            terminal.output.clear()
            terminal.wait("Wird aktualisiert")
            await_call(5)
            assert calls[4] == "/api/state?at=100", calls
            terminal.quit()
            print("Enhanced terminal: live refresh, keyboard navigation, German stats, cancel, retry, history, responsive quit and TTY restoration passed")
        finally:
            last.set()
            terminal.close()
        terminal = Terminal(base, data, plain=True)
        try:
            terminal.wait("Fleet dashboard")
            await_call(6)
            for _ in range(3):
                terminal.send("overview\n")
                try:
                    terminal.wait("Avg 15.0%", timeout=1)
                    break
                except AssertionError:
                    pass
            assert b"Avg 15.0%" in terminal.output
            assert b"\x1b[" not in terminal.output
            terminal.quit()
            print("Plain terminal: numerical statistics, no ANSI escapes, and exit passed")
        finally:
            terminal.close()
