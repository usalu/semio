"""📦️ Serve the staged Pages files with compressed text responses for local timing probes."""
from functools import lru_cache
import gzip
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from io import BytesIO
from pathlib import Path
import sys


@lru_cache(maxsize=256)
def encoded(path: Path, revision: int) -> bytes:
    return gzip.compress(path.read_bytes(), compresslevel=6, mtime=0)


class Handler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def send_head(self):
        path = Path(self.translate_path(self.path))
        if self.path == "/":
            path = path / "index.html"
        accepts_gzip = "gzip" in self.headers.get("Accept-Encoding", "")
        if not accepts_gzip or path.suffix not in {".html", ".js", ".css", ".json", ".svg", ".wasm"} or not path.is_file():
            return super().send_head()
        payload = encoded(path, path.stat().st_mtime_ns)
        self.send_response(200)
        self.send_header("Content-Type", self.guess_type(str(path)))
        self.send_header("Content-Encoding", "gzip")
        self.send_header("Vary", "Accept-Encoding")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        return BytesIO(payload)


if __name__ == "__main__":
    directory, port = sys.argv[1:]
    with ThreadingHTTPServer(("127.0.0.1", int(port)), lambda *args, **kwargs: Handler(*args, directory=directory, **kwargs)) as server:
        server.serve_forever()
