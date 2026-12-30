from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Lock, Thread
from urllib.parse import quote, urlsplit
import json
import os
import socket
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
SITE = Path(sys.argv[1]).resolve(strict=True)
lock = Lock()
active = {}
events = []
outage_until = 0

class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        global outage_until
        if self.path == "/__interrupt":
            with lock:
                outage_until = time.monotonic() + 2
                cut = [{"path": v["path"], "sent": v["sent"], "size": v["size"]} for v in active.values()]
                events.extend({"event": "cut", **item} for item in cut)
                for connection in list(active):
                    try:
                        connection.shutdown(socket.SHUT_RDWR)
                    except OSError:
                        pass
            body = json.dumps(cut).encode()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/__events":
            with lock:
                body = json.dumps(events).encode()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        self.is_part = "semio_hub_shooting_component.core.wasm.gz." in urlsplit(self.path).path
        if self.is_part and time.monotonic() < outage_until:
            with lock:
                events.append({"event": "denied", "path": self.path})
            self.send_error(503, "Temporary local test outage")
            return
        super().do_GET()

    def copyfile(self, source, output):
        if not getattr(self, "is_part", False):
            return super().copyfile(source, output)
        size = Path(source.name).stat().st_size
        with lock:
            active[self.connection] = {"path": self.path, "sent": 0, "size": size}
        try:
            while chunk := source.read(65536):
                output.write(chunk)
                with lock:
                    active[self.connection]["sent"] += len(chunk)
                time.sleep(0.02)
        except (BrokenPipeError, ConnectionResetError, OSError):
            pass
        finally:
            with lock:
                active.pop(self.connection, None)

with ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=SITE)) as server:
    thread = Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        environment = os.environ.copy()
        if len(sys.argv) > 2:
            environment["CHROME_PATH"] = str(Path(sys.argv[2]).resolve(strict=True))
        url = f"http://127.0.0.1:{server.server_port}/{quote('index.html')}"
        print(f"Checking interruption at {url}", flush=True)
        result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(TICKET / "network-interruption.ts"), url], timeout=360, env=environment)
    finally:
        server.shutdown()
        thread.join()
    raise SystemExit(result.returncode)
