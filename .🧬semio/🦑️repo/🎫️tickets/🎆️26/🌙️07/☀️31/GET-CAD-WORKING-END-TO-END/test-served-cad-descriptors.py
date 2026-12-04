"""🧪️ Exercise the real Unicode module routes with the committed CAD descriptor pairs."""

from contextlib import redirect_stdout
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import io
import json
from pathlib import Path
import runpy
import sys
import threading
from unittest.mock import patch
from urllib.parse import unquote

script = Path(__file__).with_name("check-staged-descriptors.py")
verifier = runpy.run_path(str(script))
routes = json.loads(verifier["ROUTES"].read_text(encoding="utf-8"))
files = {}
for directory, tracked in verifier["OWNERS"]:
    role = "plugin" if directory == "📐️cad" else "extension"
    source = verifier["ROOT"] / tracked
    prefix = f"{routes[role]}/{directory}/"
    files[prefix + "🛂️.descriptor.semio"] = (source / "🛂️.descriptor.semio").read_bytes()
    descriptor = json.loads((source / "🔣️.json").read_bytes())
    files[prefix + "🔣️.json"] = json.dumps(descriptor, ensure_ascii=False, separators=(",", ":")).encode()

assert verifier["semantic_json"](b"{\"value\": true}") != verifier["semantic_json"](b"{\"value\": 1}")
assert verifier["semantic_json"](b"{\"value\": 1.0}") == verifier["semantic_json"](b"{\"value\": 1}")

visits = []

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        path = unquote(self.path)
        visits.append(path)
        data = files.get(path)
        if data is None:
            self.send_error(404)
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(data)


with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
    worker = threading.Thread(target=server.serve_forever)
    worker.start()
    try:
        base = f"http://127.0.0.1:{server.server_port}/"
        with patch.object(sys, "argv", [str(script), "--base", base]):
            with redirect_stdout(io.StringIO()) as success:
                result = verifier["main"]()
            assert result == 0, success.getvalue()
            assert len(visits) == 10 and set(visits) == files.keys()
            assert success.getvalue().count("pack=MATCH json=MATCH") == 5
            pack = next(path for path in files if path.endswith("descriptor.semio") and path.startswith(routes["extension"] + "/"))
            files[pack] += b"mismatch"
            with redirect_stdout(io.StringIO()) as mutation:
                assert verifier["main"]() == 1
            assert "pack=DIFFERS json=MATCH" in mutation.getvalue()
            del files[pack]
            with redirect_stdout(io.StringIO()) as missing:
                assert verifier["main"]() == 1
            assert "HTTP Error 404" in missing.getvalue()
    finally:
        server.shutdown()
        worker.join()
print("Five real descriptor pairs passed the HTTP fixture; corrupt and missing extension Packs were rejected")
