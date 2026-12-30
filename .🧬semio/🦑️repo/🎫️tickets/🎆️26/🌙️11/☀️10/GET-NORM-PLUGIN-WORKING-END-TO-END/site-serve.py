"""🌍️ site-serve.py <folder> [port]: serves the publishable site on 127.0.0.1 with the headers of GitHub Pages and nothing else: type by extension, gzip for text, script and wasm answers only, `404.html` with status 404."""
import gzip, http.server, os, sys

FOLDER, PORT = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 8765
COMPRESSED = ("text/", "application/javascript", "application/json", "application/wasm", "image/svg+xml")


class Pages(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".svg": "image/svg+xml", ".bin": "application/octet-stream", "": "application/octet-stream"}

    def send_head(self):
        path, status = self.translate_path(self.path), 200
        if os.path.isdir(path): path = os.path.join(path, "index.html")
        if not os.path.isfile(path): path, status = os.path.join(FOLDER, "404.html"), 404
        with open(path, "rb") as file: body = file.read()
        kind = self.guess_type(path)
        self.send_response(status)
        self.send_header("Content-Type", kind)
        if kind.startswith(COMPRESSED) and "gzip" in self.headers.get("Accept-Encoding", ""):
            body = gzip.compress(body, 6)
            self.send_header("Content-Encoding", "gzip")
            self.send_header("Vary", "Accept-Encoding")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "max-age=600")
        self.send_header("Access-Control-Allow-Origin", "*")
        self.end_headers()
        import io
        return io.BytesIO(body)


http.server.ThreadingHTTPServer(("127.0.0.1", PORT), lambda *a: Pages(*a, directory=FOLDER)).serve_forever()
