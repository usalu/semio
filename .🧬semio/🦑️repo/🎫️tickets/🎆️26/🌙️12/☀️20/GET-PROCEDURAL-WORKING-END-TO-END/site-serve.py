"""🧪️ Static server like GitHub Pages for trial checks: `site-serve.py <folder> <log> [missing-substring…]` on 127.0.0.1:6199, logs `status path bytes`, answers 404 for the given substrings."""
import functools, http.server, os, sys, time, urllib.parse
folder, log, missing = sys.argv[1], sys.argv[2], sys.argv[3:]


class Handler(http.server.SimpleHTTPRequestHandler):
    def copyfile(self, source, outputfile):
        while chunk := source.read(1 << 20):
            outputfile.write(chunk)
            time.sleep(float(os.environ.get("SITE_SECONDS_PER_MB", "0")))

    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm"}

    def send_head(self):
        path = urllib.parse.unquote(self.path.split("?")[0])
        flag = any(part in path for part in missing)
        with open(log, "a") as out:
            out.write(f"{'MISSING' if flag else 'GET'} {path}\n")
        if flag:
            self.send_error(404)
            return None
        return super().send_head()

    def log_message(self, format, *args):
        if args and str(args[1] if len(args) > 1 else "").startswith("4"):
            with open(log, "a") as out:
                out.write(f"STATUS {args[1]} {urllib.parse.unquote(str(args[0]))}\n")


http.server.ThreadingHTTPServer(("127.0.0.1", 6199), functools.partial(Handler, directory=folder)).serve_forever()
