"""🧭️ Serves the built site to a browser that cannot be driven from outside, adds a script to its two pages that uses the app and reports back, and prints the reports. The folder itself stays as it is. Usage: python3 -I self-test.py <folder> <port> <seconds>; then open http://127.0.0.1:<port>/map/ and /terrain/"""
import functools, http.server, pathlib, sys, threading
SCRIPT = pathlib.Path(__file__).with_name("self-test.js").read_text(encoding="utf8")
class Pages(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript", ".wasm": "application/wasm", ".webp": "image/webp", ".woff2": "font/woff2"}
    def do_GET(self):
        route = self.path.split("?")[0]
        if route not in ("/map/", "/terrain/"):
            return super().do_GET()
        body = pathlib.Path(self.directory, route.strip("/"), "index.html").read_text(encoding="utf8").replace("</body>", f"<script>{SCRIPT}</script></body>").encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def do_POST(self):
        text = self.rfile.read(int(self.headers.get("Content-Length", 0))).decode()
        self.send_response(204)
        self.end_headers()
        if self.path == "/self-test":
            print(text, flush=True)
    def log_message(self, form, *args):
        if len(args) > 1 and str(args[1])[:1] in "45":
            print("REQUEST", *args, flush=True)
server = http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2])), functools.partial(Pages, directory=sys.argv[1]))
threading.Timer(float(sys.argv[3]), server.shutdown).start()
server.serve_forever()
