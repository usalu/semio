"""🧪️ Exercise the pinned browser acceptance server over real loopback HTTP."""

from hashlib import sha256
from http.server import ThreadingHTTPServer
import json
from pathlib import Path
import runpy
from subprocess import CalledProcessError, CompletedProcess
from tempfile import TemporaryDirectory
from threading import Thread
import unittest
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen

TICKET = Path(__file__).resolve().parent
runner = runpy.run_path(str(TICKET / "run-browser-acceptance.py"))
package_handler = runner["package_handler"]


class BrowserReceiptLaw(unittest.TestCase):
    def test_a_passing_case_cannot_cover_up_a_transient_receipt_fault(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            site = Path(temporary).resolve()
            page = site / "index.html"
            body = b"home"
            page.write_bytes(body)
            receipt = json.dumps({"files": [{"path": page.name, "bytes": len(body), "sha256": sha256(body).hexdigest()}]}).encode()
            (site / ".semio-site.json").write_bytes(receipt)

            def passing_case(command, **_):
                page.write_bytes(b"HOME")
                try:
                    with self.assertRaises(HTTPError) as changed:
                        urlopen(command[-1], timeout=3)
                    with changed.exception as response:
                        self.assertEqual(response.code, 409)
                finally:
                    page.write_bytes(body)
                return CompletedProcess(command, 0)

            with patch("subprocess.run", side_effect=passing_case):
                result = runner["main"]([str(site), "--receipt-sha256", sha256(receipt).hexdigest()], cases={"fixture": ("fixture.ts",)})
            self.assertEqual(result, 1)
            self.assertEqual(page.read_bytes(), body)

    def test_repeated_recovery_is_a_required_release_gate(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            site = Path(temporary).resolve()
            receipt = b"frozen receipt"
            (site / ".semio-site.json").write_bytes(receipt)
            acceptance = runpy.run_path(str(TICKET / "accept-startup-update.py"))["main"]
            attempts = []

            def fail_recovery(command, **_):
                attempts.append(command)
                if "repeated-recovery" in command:
                    raise CalledProcessError(1, command)
                raise AssertionError("Release acceptance must require repeated worker recovery first")

            with patch.dict(acceptance.__globals__, {"run": fail_recovery}):
                with self.assertRaises(CalledProcessError):
                    acceptance(["--sibling", str(site), "--candidate", str(site)])
            self.assertEqual(len(attempts), 1)
            command = attempts[0]
            self.assertEqual(command[command.index("--receipt-sha256") + 1], sha256(receipt).hexdigest())
            self.assertEqual(
                [command[i + 1] for i, value in enumerate(command) if value == "--case"],
                ["worker-recovery", "library-handover", "repeated-recovery"],
            )

    def test_cold_budget_counts_get_bodies_but_never_head_content_length(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            site = Path(temporary).resolve()
            bodies = {"index.html": b"home", "core.wasm.gz": b"wasm-data"}
            files = []
            for name, body in bodies.items():
                (site / name).write_bytes(body)
                files.append({"path": name, "bytes": len(body), "sha256": sha256(body).hexdigest()})
            receipt = json.dumps({"files": files}).encode()
            (site / ".semio-site.json").write_bytes(receipt)

            def requests(command, **_):
                page = command[-1]
                core = page.replace("index.html", "core.wasm.gz")
                with urlopen(page, timeout=3) as response:
                    self.assertEqual(response.read(), bodies["index.html"])
                with urlopen(Request(core, method="HEAD"), timeout=3) as response:
                    self.assertEqual(response.headers["Content-Length"], str(len(bodies["core.wasm.gz"])))
                    self.assertEqual(response.read(), b"")
                for _ in range(2):
                    with urlopen(core, timeout=3) as response:
                        self.assertEqual(response.read(), bodies["core.wasm.gz"])
                return CompletedProcess(command, 0)

            args = [str(site), "--receipt-sha256", sha256(receipt).hexdigest()]
            seen = len(bodies["index.html"]) + 2 * len(bodies["core.wasm.gz"])
            with patch("subprocess.run", side_effect=requests):
                self.assertEqual(runner["main"]([*args, "--max-response-bytes", str(seen)], cases={"fixture": ("fixture.ts",)}), 0)
                self.assertEqual(runner["main"]([*args, "--max-response-bytes", str(seen - 1)], cases={"fixture": ("fixture.ts",)}), 1)

    def test_receipt_pins_requested_bytes_and_real_fallback(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            site = Path(temporary).resolve()
            pages = {"index.html": b"home", "404.html": b"missing", "🔎️.html": b"direct"}
            files = []
            for path, body in pages.items():
                (site / path).write_bytes(body)
                files.append({"path": path, "bytes": len(body), "sha256": sha256(body).hexdigest()})
            (site / "unlisted.html").write_bytes(b"outside receipt")
            receipt = json.dumps({"files": files}).encode()
            (site / ".semio-site.json").write_bytes(receipt)
            faults = []
            with self.assertRaisesRegex(ValueError, "differs from the accepted digest"):
                package_handler(site, None, sha256(receipt + b"\n").hexdigest(), faults)
            handler = package_handler(site, None, sha256(receipt).hexdigest(), faults)
            with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
                thread = Thread(target=server.serve_forever)
                thread.start()
                try:
                    origin = f"http://127.0.0.1:{server.server_port}"
                    with urlopen(origin + "/", timeout=3) as response:
                        self.assertEqual((response.status, response.read()), (200, pages["index.html"]))
                    with urlopen(origin + "/" + quote("🔎️.html") + "?view=direct", timeout=3) as response:
                        self.assertEqual((response.status, response.read()), (200, pages["🔎️.html"]))
                    with self.assertRaises(HTTPError) as absent:
                        urlopen(origin + "/unlisted.html", timeout=3)
                    with absent.exception as response:
                        self.assertEqual((response.code, response.read()), (404, pages["404.html"]))
                    (site / "index.html").write_bytes(b"HOME")
                    with self.assertRaises(HTTPError) as altered:
                        urlopen(origin + "/", timeout=3)
                    with altered.exception as response:
                        self.assertEqual(response.code, 409)
                    (site / "index.html").write_bytes(pages["index.html"])
                    self.assertEqual(faults, ["index.html"])
                finally:
                    server.shutdown()
                    thread.join()


if __name__ == "__main__":
    unittest.main()
