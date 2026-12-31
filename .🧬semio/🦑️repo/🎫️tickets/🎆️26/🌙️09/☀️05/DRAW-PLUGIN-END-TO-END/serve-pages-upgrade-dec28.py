from __future__ import annotations

import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

def pages_upgrade_server(baseline: Path, candidate: Path, port: int):
    root = baseline.resolve()
    candidate = candidate.resolve()
    assert (root / "semio-release.json").is_file()
    assert (candidate / "semio-release.json").is_file()

    class Handler(SimpleHTTPRequestHandler):
        def send_head(self):
            self.directory = str(root)
            del self.headers["If-Modified-Since"]
            return super().send_head()

        def end_headers(self):
            self.send_header("Cache-Control", "no-store")
            super().end_headers()

        def do_GET(self):
            if self.path == "/__draw_test_update_gate":
                body = b"<!doctype html><title>Draw update test gate</title>"
                self.send_response(200)
                self.send_header("Content-Type", "text/html; charset=utf-8")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
                return
            super().do_GET()

        def do_POST(self):
            nonlocal root
            if self.path != "/__draw_test_upgrade":
                self.send_error(404)
                return
            root = candidate
            self.send_response(204)
            self.end_headers()


    return ThreadingHTTPServer(("127.0.0.1", port), Handler)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("port", type=int)
    options = parser.parse_args()
    with pages_upgrade_server(options.baseline, options.candidate, options.port) as server:
        server.serve_forever()
