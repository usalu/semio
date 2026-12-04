"""🧪 Exercise issued component reference comparison through the actual CAD HTTP verifier."""

from copy import deepcopy
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import subprocess
import runpy
import tempfile
import threading
import unittest
from urllib.parse import unquote

TICKET = Path(__file__).resolve().parent
ROUTES = json.loads(Path(runpy.run_path(str(TICKET / "check-staged-descriptors.py"))["ROUTES"]).read_text())
FIXTURE = json.loads((TICKET / "cad-managed-reference-fixture.json").read_text())
RECEIPT = "🧾️receipt.json"


class ServedCadReferenceLaw(unittest.TestCase):
    def run_reference(self, mutate_reference=None, mutate_files=None, managed=True):
        def digest(data):
            return sha256(data).hexdigest()

        source = FIXTURE["componentReceipt"]
        receipt = (json.dumps(source, separators=(",", ":")) + "\n").encode()
        files = {path: text.encode() for path, text in FIXTURE["cores"].items()}
        reference = {
            "version": 1,
            "identity": "published",
            "pluginId": source["pluginId"],
            "mode": source["profile"],
            "rawComponentSha256": source["wasmSha256"],
            "componentReceiptSha256": digest(receipt),
            "cores": [
                {"path": path, "bytes": len(data), "sha256": digest(data)} for path, data in files.items()
            ],
        }
        files[RECEIPT] = receipt
        if mutate_reference:
            mutate_reference(reference)
        if mutate_files:
            mutate_files(files)
        route = f"{ROUTES['plugin']}/📐️cad/"

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                path = unquote(self.path).removeprefix(route)
                if path not in files:
                    self.send_error(404)
                    return
                self.send_response(200)
                self.end_headers()
                self.wfile.write(files[path])

        with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
            worker = threading.Thread(target=server.serve_forever)
            worker.start()
            try:
                with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
                    path = Path(temporary)
                    if managed:
                        ref = path / "reference.json"
                        ref.write_text(json.dumps(reference))
                        args = ["--managed-reference", str(ref)]
                    else:
                        for core, content in FIXTURE["cores"].items():
                            (path / core).write_text(content)
                        args = [source["wasmSha256"], str(path)]
                    command = [
                        "repo", "tools", "exec", "--light", "bun", "--",
                        str(TICKET / "verify-served-cad.ts"), f"http://127.0.0.1:{server.server_port}/",
                        *args,
                    ]
                    return subprocess.run(command, capture_output=True, text=True, timeout=30)
            finally:
                server.shutdown()
                worker.join()

    def test_exact_published_identity_and_both_cores(self):
        result = self.run_reference()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.count("Verified served CAD core"), len(FIXTURE["cores"]))

    def test_native_fallback_reference_keeps_its_exact_core_check(self):
        result = self.run_reference(managed=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.count("Verified served CAD core"), len(FIXTURE["cores"]))

    def test_published_reference_rejects_unsorted_and_undeclared_data(self):
        for update in (lambda ref: ref["cores"].reverse(), lambda ref: ref.update({"fresh": True})):
            with self.subTest(update=update):
                result = self.run_reference(mutate_reference=update)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("invalid managed CAD reference", result.stderr)

    def test_tampered_receipt_with_same_raw_component_hash_is_rejected(self):
        result = self.run_reference(mutate_files=lambda files: files.update({RECEIPT: files[RECEIPT] + b"\n"}))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("published component receipt", result.stderr)

    def test_wrong_size_or_changed_core_is_rejected(self):
        changed = next(iter(FIXTURE["cores"]))
        for update in (lambda data: data + b"!", lambda data: b"x" * len(data)):
            with self.subTest(update=update):
                result = self.run_reference(mutate_files=lambda files: files.update({changed: update(files[changed])}))
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(f"{changed} differs", result.stderr)

    def test_duplicate_or_foreign_core_rows_are_rejected(self):
        duplicate = lambda ref: ref["cores"].append(deepcopy(ref["cores"][0]))
        foreign = lambda ref: ref["cores"][0].update({"path": "../foreign.core.wasm"})
        for update in (duplicate, foreign):
            with self.subTest(update=update):
                result = self.run_reference(mutate_reference=update)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("invalid managed CAD reference", result.stderr)
        result = self.run_reference(mutate_reference=lambda ref: ref["cores"][-1].update({"path": "standalone.core.wasm"}))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("invalid managed CAD core", result.stderr)


if __name__ == "__main__":
    unittest.main()
