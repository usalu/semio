"""🌐️ Serves a folder the way GitHub Pages does: directory index, 404.html, no special headers. Usage: python3 -I serve.py <folder> [<port>] [<unavailable flag path>]"""
import functools, http.server, os, sys
from pathlib import Path
class Pages(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript", ".wasm": "application/wasm", ".webp": "image/webp", ".woff2": "font/woff2"}
    def send_head(self):
        if len(sys.argv) > 3 and os.path.exists(sys.argv[3]):
            if Path(sys.argv[3]).read_text(encoding="utf-8") == "disconnect":
                self.close_connection = True
                return None
            self.send_response(503)
            self.send_header("Content-Length", "0")
            self.end_headers()
            return None
        return super().send_head()

    def send_error(self, code, message=None, explain=None):
        page = os.path.join(self.directory, "404.html")
        if code != 404 or not os.path.exists(page):
            return super().send_error(code, message, explain)
        body = open(page, "rb").read()
        self.send_response(404)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, form, *args):
        if len(args) > 1 and str(args[1]) != "200":
            super().log_message(form, *args)
http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2]) if len(sys.argv) > 2 else 6099), functools.partial(Pages, directory=sys.argv[1])).serve_forever()
