"""🌐️ Serves a folder the way GitHub Pages does: directory index, 404.html, no special headers. Usage: python3 -I serve.py <folder> [<port>] [<unavailable flag path>]"""
import functools, http.server, os, sys
from pathlib import Path
class Pages(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript", ".wasm": "application/wasm", ".webp": "image/webp", ".woff2": "font/woff2"}
    def __init__(self, *args, unavailable=None, **kwargs):
        self.unavailable = unavailable
        super().__init__(*args, **kwargs)

    def send_head(self):
        if self.unavailable is not None and self.unavailable.exists():
            if self.unavailable.read_text(encoding="utf-8") == "disconnect":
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
def create_server(directory, port, unavailable=None):
    handler = functools.partial(Pages, directory=directory, unavailable=unavailable)
    return http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)


if __name__ == "__main__":
    port = int(sys.argv[2]) if len(sys.argv) > 2 else 6099
    unavailable = Path(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] else None
    with create_server(sys.argv[1], port, unavailable) as server:
        if sys.argv[4:] == ["--ready"]:
            print("READY", flush=True)
        server.serve_forever()
