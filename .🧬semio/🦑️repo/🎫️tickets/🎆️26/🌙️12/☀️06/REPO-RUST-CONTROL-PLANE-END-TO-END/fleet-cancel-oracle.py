import json
import socket
import sys
from contextlib import ExitStack
from http.client import HTTPConnection, IncompleteRead
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from queue import Queue
from threading import Thread


def verify(stage):
    seen = []
    closed = Queue()

    class HeldResult(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def do_GET(self):
            kind = self.path.removeprefix("/")
            seen.append(kind)
            self.send_response(200)
            self.send_header("Content-Length", "2")
            self.end_headers()
            if kind != stage:
                self.wfile.write(b"ok")
                return
            self.wfile.write(b"o")
            self.wfile.flush()
            self.close_connection = True
            self.connection.settimeout(3)
            closed.put(self.connection.recv(1) == b"")

    with ThreadingHTTPServer(("127.0.0.1", 0), HeldResult) as server:
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            with ExitStack() as requests:
                def get(kind):
                    client = HTTPConnection("127.0.0.1", server.server_port, timeout=3)
                    requests.callback(client.close)
                    client.request("GET", "/" + kind)
                    return client, client.getresponse()

                action = get("ac")
                if stage == "ac":
                    pending = [action]
                else:
                    if action[1].read() != b"ok":
                        raise AssertionError("action result did not complete")
                    pending = [get("cas"), get("cas")]
                for _, response in pending:
                    if response.read(1) != b"o":
                        raise AssertionError("the response must be open before cancellation")
                for client, _ in pending:
                    client.sock.shutdown(socket.SHUT_RDWR)
                incomplete = 0
                for _, response in pending:
                    try:
                        response.read()
                    except IncompleteRead:
                        incomplete += 1
                disconnected = sum(closed.get(timeout=3) for _ in pending)
        finally:
            server.shutdown()
            thread.join()
    return dict(stage=stage, requests=seen, closed=disconnected,
                installed=incomplete == 0, outcome="fault" if incomplete else "hit")


vectors = json.loads(Path(sys.argv[1]).read_text())
actual = [verify(row["stage"]) for row in vectors]
assert actual == vectors, (actual, vectors)
print(json.dumps(actual))
