"""🌐 Serve an existing immutable Pages tree for the handover probe."""
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import sys

root = Path(sys.argv[1]).resolve()
if not (root / "semio-release.json").is_file():
    raise SystemExit("Pages manifest missing")
handler = functools.partial(SimpleHTTPRequestHandler, directory=str(root))
with ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2])), handler) as server:
    server.serve_forever()
