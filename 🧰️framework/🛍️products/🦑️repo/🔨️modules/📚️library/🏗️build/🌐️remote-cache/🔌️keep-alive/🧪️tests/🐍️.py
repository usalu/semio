"""Independent oracle of the keep-alive client: an HTTP/1.1 server written with Python's standard library only (no code shared with the TypeScript client).

Modes:
  serve VECTORS   prints {"port": N} and serves every request as the vector `answers` say; GET /__log returns what it saw.
  paths VECTORS   prints the relay socket names the vectors expect, computed with hashlib.
"""
import hashlib, json, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

def body_of(spec):
    if spec is None:
        return b""
    if "text" in spec:
        return spec["text"].encode("utf-8")
    return bytes([spec["fill"]]) * spec["length"]

class Server(ThreadingHTTPServer):
    daemon_threads = True
    request_queue_size = 1024
    connections = 0
    log = []
    lock = threading.Lock()
    def handle_error(self, request, client_address):
        pass

def make(vectors):
    answers = vectors["answers"]
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"
        def setup(self):
            super().setup()
            with Server.lock:
                Server.connections += 1
        def log_message(self, *args):
            pass
        def handle_any(self):
            if self.path == "/__log":
                with Server.lock:
                    payload = json.dumps({"connections": Server.connections, "requests": Server.log}).encode()
                self.send_response(200); self.send_header("content-length", str(len(payload))); self.end_headers(); self.wfile.write(payload); return
            if self.path == "/__reset":
                with Server.lock:
                    Server.connections = 0; Server.log = []
                self.send_response(200); self.send_header("content-length", "0"); self.end_headers(); return
            length = int(self.headers.get("content-length") or 0)
            if self.headers.get("transfer-encoding", "").lower() == "chunked":
                received = b""
                while True:
                    size = int(self.rfile.readline().strip() or b"0", 16)
                    if size == 0:
                        self.rfile.readline(); break
                    received += self.rfile.read(size); self.rfile.readline()
            else:
                received = self.rfile.read(length) if length else b""
            seen = {"method": self.command, "target": self.path, "bodyBytes": len(received), "bodySha256": hashlib.sha256(received).hexdigest(), "headers": {name.lower(): value for name, value in self.headers.items()}}
            with Server.lock:
                Server.log.append(seen)
            key = self.path.split("?")[0]
            answer = answers.get(key, answers.get("*"))
            payload = body_of(answer.get("body"))
            self.send_response(answer["status"])
            for name, value in answer.get("headers", {}).items():
                self.send_header(name, value)
            if answer["status"] not in (204, 304):
                self.send_header("content-length", str(len(payload)))
            self.end_headers()
            if self.command != "HEAD" and answer["status"] not in (204, 304):
                try:
                    self.wfile.write(payload)
                except (BrokenPipeError, ConnectionResetError):
                    return
            if answer.get("closeAfter"):
                self.close_connection = True
        do_GET = do_PUT = do_POST = do_DELETE = do_HEAD = do_OPTIONS = handle_any
    return Handler

def paths(vectors):
    rows = []
    for row in vectors["relayPaths"]:
        digest = hashlib.sha256((row["user"] + "\n" + row["root"]).encode("utf-8")).hexdigest()[:12]
        name = "semio-cache-relay-" + digest
        if row["platform"] == "win32":
            rows.append("\\\\.\\pipe\\" + name)
        else:
            first = row["temporary"].rstrip("/") + "/" + name + ".sock"
            rows.append(first if len(first) <= 100 else "/tmp/" + name + ".sock")
    return rows

if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    vectors = json.load(open(path, encoding="utf-8"))
    if mode == "paths":
        print(json.dumps(paths(vectors)))
    else:
        server = Server(("127.0.0.1", 0), make(vectors))
        print(json.dumps({"port": server.server_address[1]}), flush=True)
        server.serve_forever()
