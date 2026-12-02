"""Verify matching and mismatched Firefox preview receipts after a transient timeout."""

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Thread
import time
from urllib.parse import unquote

ticket = Path(__file__).resolve().parent
bun = Path(sys.argv[1]).resolve()


def verify_case(first_response_delay, expected_requests, matching_process=False):
    requests = []

    class Preview(BaseHTTPRequestHandler):
        def do_GET(self):
            component = unquote(self.path).split("/")[-2]
            requests.append(component)
            if len(requests) == 1:
                time.sleep(first_response_delay)
            digest = "expected" if matching_process and component == "🏭️process" else "wrong"
            body = json.dumps({"wasmSha256": digest}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            try:
                self.end_headers()
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass

        def log_message(self, *_):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Preview) as preview:
        thread = Thread(target=preview.serve_forever, daemon=True)
        thread.start()
        generated = ticket / "🗑️generated"
        generated.mkdir(exist_ok=True)
        try:
            with tempfile.TemporaryDirectory(dir=generated) as scratch:
                receipt = Path(scratch) / "expected.json"
                receipt.write_text(json.dumps({"wasmSha256": "expected"}))
                env = dict(os.environ, HUB_RECEIPT=str(receipt), ROBOTIC_RECEIPT=str(receipt) if matching_process else "", FIREFOX_BINARY=str(Path(scratch) / "unexpected-firefox"), PROCESS_URL=f"http://127.0.0.1:{preview.server_port}/")
                run = subprocess.run([bun, ticket / "verify-process-firefox-bidi.ts"], env=env, capture_output=True, text=True, timeout=40)
                assert run.returncode != 0
                assert requests == expected_requests, (requests, run.stderr)
                assert "serves a different receipt" in run.stderr and expected_requests[-1] in run.stderr, run.stderr
        finally:
            preview.shutdown()
            thread.join()


verify_case(0, ["🏭️process"])
verify_case(11, ["🏭️process", "🏭️process"])
verify_case(11, ["🏭️process", "🏭️process", "🤖️process-extension-robotic"], matching_process=True)
print("Preview verification accepts a matching retry and stops on a mismatched receipt")
