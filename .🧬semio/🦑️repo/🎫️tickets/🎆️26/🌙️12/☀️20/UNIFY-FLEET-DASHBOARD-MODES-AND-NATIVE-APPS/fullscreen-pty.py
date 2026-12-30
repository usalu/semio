import fcntl
import http.server
import json
import os
import pathlib
import pty
import select
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time

import pyte

ticket = pathlib.Path(__file__).parent
binary = pathlib.Path(sys.argv[1]).resolve()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

actions = []
fixture = {
    "nodes": [
        {"id": "alpha-fixture", "os": "Fixture OS A", "cpu": 10, "memory": 42, "power": 16, "at": 1, "processes":[{"pid":444,"name":"fixture-process"}], "blockers": []},
        {"id": "beta-fixture", "os": "Fixture OS B", "cpu": 20, "memory": 52, "power": 26, "at": 1, "processes":[{"pid":444,"name":"fixture-process"}], "blockers": []},
    ],
    "samples": [{"node": "alpha-fixture", "at":1, "cpu": 10, "memory": 42, "power": 16}],
    "clients": ["codex"],
    "projects": ["fixture-package"],
    "dag":[{"id":"core","dependencies":[]},{"id":"main","dependencies":["core"]}],
}


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        assert self.path == "/api/action"
        actions.append(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))
        payload = b'{"ok":true}'
        self.send_response(200)
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        payload = json.dumps({**fixture,"projects":[{"id":"core","name":"Core"}]} if self.path.startswith("/api/codebase") else fixture).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)


class Terminal:
    def __init__(self, base, data):
        self.master, self.slave = pty.openpty()
        self.before = termios.tcgetattr(self.slave)
        self.screen = pyte.Screen(140, 40)
        self.stream = pyte.ByteStream(self.screen)
        self.output = bytearray()
        self.resize(140, 40, False)
        env = os.environ.copy()
        env.pop("NO_COLOR", None)
        env.update({"SEMIO_LANGUAGE": "en", "SEMIO_DASHBOARD_URL": base,
                    "SEMIO_DASHBOARD_TOKEN": "fixture-local-test-token-123",
                    "SEMIO_DASHBOARD_DATA": data, "TERM": "xterm-256color"})
        self.process = subprocess.Popen([binary, "tui"], env=env, stdin=self.slave,
                                        stdout=self.slave, stderr=self.slave)

    def resize(self, width, height, notify=True):
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
        self.screen.resize(height, width)
        if notify:
            os.kill(self.process.pid, signal.SIGWINCH)

    def send(self, value):
        os.write(self.master, value.encode())

    def wait(self, predicate, description, timeout=8):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if predicate("\n".join(self.screen.display)):
                return
            if select.select([self.master], [], [], 0.1)[0]:
                try:
                    chunk = os.read(self.master, 65536)
                except OSError:
                    break
                self.output.extend(chunk)
                self.stream.feed(chunk)
            if self.process.poll() is not None:
                break
        raise AssertionError(f"{description}\n" + "\n".join(self.screen.display))

    def contains(self, text):
        self.wait(lambda screen: text.lower() in screen.lower(), f"Missing {text!r}")

    def settle(self):
        while select.select([self.master], [], [], 0.12)[0]:
            data = os.read(self.master,65536)
            self.output.extend(data)
            self.stream.feed(data)
        return self.screen.display

    def mouse(self,x,y,button=0,drag=None):
        seq = f"\x1b[<{button};{x+1};{y+1}M"
        if drag:
            x,y=drag
            seq += f"\x1b[<32;{x+1};{y+1}M"
        self.send(seq+f"\x1b[<{button};{x+1};{y+1}m")
        return self.settle()

    def close(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        os.close(self.master)
        os.close(self.slave)


with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(dir=generated) as data:
        terminal = Terminal(f"http://127.0.0.1:{server.server_port}", data)
        try:
            terminal.contains("alpha-fixture")
            terminal.contains("beta-fixture")
            assert b"\x1b[?1049h" in terminal.output, "alternate screen was not entered"
            view = terminal.settle()
            assert view[3].index("Power") < view[3].index("System")
            assert "Inspector" in view[2] and "CPU" in view[25]
            assert b"\x1b[?1003h" in terminal.output
            sy=next(i for i,s in enumerate(view) if i>26 and "●" in s)
            sx=view[sy].index("●")
            terminal.send(f"\x1b[<35;{sx+1};{sy+1}M")
            hint=terminal.settle()[-2]
            assert "alpha-fixture" in hint and "CPU 10.0%" in hint, hint
            before=terminal.screen.buffer[5][26].bg
            terminal.send("\x1b[<35;27;6M")
            view=terminal.settle()
            assert "beta-fixture" in view[-2] and "alpha-fixture" in view[0]
            assert terminal.screen.buffer[5][26].bg!=before
            x=view[3].index("CPU")
            menu=terminal.mouse(x,3,button=2)
            assert "Sort ascending" in menu[4] and "↑CPU" not in "".join(menu)
            terminal.send(f"\x1b[<35;{x+3};6M")
            view=terminal.settle()
            assert terminal.screen.buffer[5][x+3].bg!=terminal.screen.buffer[4][x+3].bg
            view=terminal.mouse(0,0)
            assert "Sort ascending" not in "".join(view) and "↑CPU" not in view[3]
            terminal.send("\x1b[21;2~")
            terminal.contains("Focus record")
            terminal.send("\x1b")
            terminal.settle()
            assert "beta-fixture" in terminal.mouse(26,5)[0]
            assert "alpha-fixture" in terminal.mouse(26,4)[0]
            view = terminal.mouse(view[3].index("CPU"),3)
            assert "↑CPU" in view[3]
            terminal.send(" T")
            view=terminal.settle()
            assert "1 selected" in view[2]
            terminal.send("\x01")
            assert "2 selected" in terminal.settle()[2]
            terminal.send("IT")
            view=terminal.settle()
            assert "0 selected" in view[2]
            view = terminal.mouse(view[3].index("CPU"),3)
            assert "beta-fixture" in view[4] and "alpha-fixture" in view[5]
            edge = view[3].index("│",22)
            view = terminal.mouse(edge,3,drag=(edge+4,3))
            assert view[3].index("│",22)==edge+4
            view = terminal.mouse(18,6,drag=(21,6))
            assert view[3].index("│")==21
            view = terminal.mouse(105,6,drag=(101,6))
            assert view[2].index("Inspector")==103
            view = terminal.mouse(29,25,drag=(29,22))
            assert "CPU" in view[22]
            view=terminal.mouse(27,5,button=2)
            assert "Choose prompt client" in "".join(view)
            terminal.send("\x1b")
            terminal.settle()
            terminal.send("g")
            view=terminal.settle()
            assert "▾" in view[4]
            assert "▸" in terminal.mouse(26,4)[4]
            terminal.send("g1")
            terminal.settle()
            if os.environ.get("PREVIEW_FIXTURE"):
                print("\n".join(terminal.screen.display))
            terminal.send("\x1b[B")
            terminal.resize(120, 35)
            terminal.contains("beta-fixture")
            terminal.send("/alpha-fixture\r")
            terminal.wait(lambda s: "alpha-fixture" in s and "beta-fixture" not in s,
                          "search did not filter the second machine")
            terminal.send("\x1b")
            terminal.contains("beta-fixture")
            terminal.send("g")
            terminal.send("?")
            terminal.contains("Shift Tab")
            terminal.send("\x1b")
            for key, label in [("2", "repo   Machines"), ("3", "repo   Topology"), ("4", "repo   Codebase"),
                               ("5", "repo   Packages"), ("6", "repo   Dependencies")]:
                terminal.send(key)
                terminal.contains(label)
            terminal.contains("core")
            terminal.send("z")
            terminal.contains("All packages")
            view=terminal.settle()
            if os.environ.get("PREVIEW_FIXTURE"):
                print("\n".join(view[:16]))
            terminal.send("B")
            terminal.contains("Drag a rectangle")
            view=terminal.mouse(0,3,drag=(65,9))
            assert "2 selected" in view[-2],view[-2]
            terminal.send("I")
            assert "0 selected" in terminal.settle()[-2]
            terminal.send("B")
            view=terminal.settle()
            y=next(i for i,s in enumerate(view[3:],3) if "main" in s)
            x=view[y].index("main")
            terminal.send(f"\x1b[<35;{x+1};{y+1}M")
            assert "main" in terminal.settle()[-2]
            view=terminal.mouse(x,y,button=2)
            assert "Open plotted record" in "".join(view)
            terminal.send("\x1b")
            terminal.settle()
            terminal.send("z/package:core\r")
            terminal.contains("DAG · Filtered")
            view=terminal.settle()
            assert "core" in "".join(view[4:]) and "main" not in "".join(view[4:])
            terminal.send("\x1b")
            terminal.settle()
            terminal.send("m")
            terminal.contains("Neighbors")
            terminal.send("1")
            terminal.contains("alpha-fixture")
            terminal.send("c")
            terminal.contains("codex")
            terminal.send("\rhello fixture\r")
            terminal.contains("Response")
            assert actions.pop()==dict(action="prompt",node="alpha-fixture",client="codex",prompt="hello fixture")
            terminal.send("\x1bx")
            terminal.contains("fixture-process")
            terminal.send("K")
            terminal.contains("Confirm action")
            terminal.send("\x1b")
            terminal.settle()
            assert not actions
            terminal.send("Ky")
            terminal.contains("Response")
            assert actions.pop()==dict(action="kill",node="alpha-fixture",pid=444)
            terminal.send("\x1bd")
            terminal.contains("fixture-package")
            terminal.settle()
            terminal.send("\ry")
            terminal.contains("Response")
            assert actions.pop()==dict(action="dev",node="alpha-fixture",project="fixture-package")
            terminal.send("\x1b1t\x15123\r")
            terminal.contains("History at 123")
            terminal.send("Cy")
            terminal.settle()
            assert not actions
            terminal.send("l")
            terminal.resize(80,24)
            terminal.settle()
            terminal.send("i")
            terminal.contains("Inspector")
            terminal.resize(42,12)
            terminal.settle()
            terminal.send("q")
            terminal.wait(lambda _: b"\x1b[?1049l" in terminal.output, "alternate screen exit")
            assert terminal.process.wait(timeout=5) == 0
            while select.select([terminal.master], [], [], 0)[0]:
                try:
                    terminal.output.extend(os.read(terminal.master, 65536))
                except OSError:
                    break
            assert b"\x1b[?1049l" in terminal.output, "alternate screen was not restored"
            assert b"\x1b[?1003l" in terminal.output
            assert b"\x1b[?25h" in terminal.output, "cursor was not restored"
            assert terminal.before == termios.tcgetattr(terminal.slave), "terminal settings were not restored"
            print("Fullscreen navigation, filtering, views, resize and terminal restoration passed")
        finally:
            terminal.close()
