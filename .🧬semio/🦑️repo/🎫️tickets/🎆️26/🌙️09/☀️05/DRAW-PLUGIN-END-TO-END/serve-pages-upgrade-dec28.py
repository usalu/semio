from __future__ import annotations

import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("baseline", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("port", type=int)
options = parser.parse_args()
root = options.baseline.resolve()
candidate = options.candidate.resolve()
assert (root / "semio-release.json").is_file()
assert (candidate / "semio-release.json").is_file()


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=root, **kwargs)

    def do_POST(self):
        global root
        if self.path != "/__draw_test_upgrade":
            self.send_error(404)
            return
        root = candidate
        self.send_response(204)
        self.end_headers()


with ThreadingHTTPServer(("127.0.0.1", options.port), Handler) as server:
    server.serve_forever()
