"""🧪 Exercise actual React launch admission with pinned proofs and local redirects."""
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
from urllib.parse import unquote

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
cases = json.loads((ticket / "react-publication-admission-cases.json").read_text(encoding="utf-8"))
contents = {"🔣️.json": b"descriptor", "🌉️bridge.js": b"bridge", "core.wasm": b"core"}
proof = json.dumps({name: sha256(value).hexdigest() for name, value in contents.items()}).encode()
paths = {"root": "/", "worker": "/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js",
         "module": "/🔌️plugin-modules/📏️layout/core.wasm"}
requests = []
redirection = ""

class Server(BaseHTTPRequestHandler):
    def do_GET(self):
        path = unquote(self.path)
        requests.append(path)
        if path == paths.get(redirection):
            self.send_response(302)
            self.send_header("Location", "/redirect-target" + self.path)
            self.end_headers()
            return
        path = path.removeprefix("/redirect-target")
        body = contents.get(path.rsplit("/", 1)[-1], b"hmr off")
        self.send_response(200)
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass

server = ThreadingHTTPServer(("127.0.0.1", 0), Server)
thread = threading.Thread(target=server.serve_forever)
thread.start()
suffix = str(os.getpid())
proof_path = generated / f"react-proof-admission-{suffix}.json"
source_path = generated / f"react-proof-admission-{suffix}.log"
try:
    source_path.write_text(f"[dev] serving layout for agent test at http://127.0.0.1:{server.server_port}\n", encoding="utf-8")
    env = dict(os.environ, SEMIO_JOURNEY_SERVER_LOG=source_path.name, SEMIO_JOURNEY_DRIVERS="clipboard-remount",
               SEMIO_JOURNEY_EXPECTED_WORKER_SHA256="0" * 64, SEMIO_JOURNEY_EXPECTED_MODULE_PROOF=str(proof_path),
               SEMIO_JOURNEY_EXPECTED_MODULE_PROOF_SHA256=sha256(proof).hexdigest())
    for case in cases:
        redirection = case["redirect"]
        requests.clear()
        proof_path.write_bytes(proof + (b"\n" if case["proof"] == "replacement" else b""))
        result = subprocess.run([sys.executable, str(ticket / "react-worker-wait.py")], env=env,
                                capture_output=True, text=True, timeout=8)
        assert result.returncode == 1 and case["reason"] in result.stdout + result.stderr, (case["name"], result.stdout, result.stderr)
        assert bool(requests) == case["requests"], (case["name"], requests)
        assert not any(path.startswith("/redirect-target") for path in requests), (case["name"], requests)
finally:
    server.shutdown()
    thread.join()
    server.server_close()
    proof_path.unlink(missing_ok=True)
    source_path.unlink(missing_ok=True)
print(f"{len(cases)} React publication admission cases passed")
