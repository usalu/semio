from __future__ import annotations

import importlib.util
import os
import unittest
from http.client import HTTPConnection
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread

module_path = Path(__file__).with_name("serve-pages-upgrade-dec28.py")
spec = importlib.util.spec_from_file_location("draw_upgrade_server", module_path)
assert spec is not None and spec.loader is not None
harness = importlib.util.module_from_spec(spec)
spec.loader.exec_module(harness)


class DrawUpgradeServerTest(unittest.TestCase):
    def test_candidate_replaces_baseline_with_identical_file_times(self):
        generated = module_path.parent / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=generated) as output:
            root = Path(output)
            baseline, candidate = root / "baseline", root / "candidate"
            for site, body in [(baseline, b'{"version":"old"}'), (candidate, b'{"version":"new"}')]:
                site.mkdir()
                manifest = site / "semio-release.json"
                manifest.write_bytes(body)
                (site / "index.html").write_bytes(b"<!doctype html>" + body)
                os.utime(manifest, (1720000000, 1720000000))

            with harness.pages_upgrade_server(baseline, candidate, 0) as server:
                thread = Thread(target=server.serve_forever)
                thread.start()

                def request(method, path, headers=None):
                    conn = HTTPConnection("127.0.0.1", server.server_port, timeout=3)
                    try:
                        conn.request(method, path, headers=headers or {})
                        response = conn.getresponse()
                        return response.status, response.read(), dict(response.getheaders())
                    finally:
                        conn.close()

                try:
                    self.assertEqual(request("GET", "/")[:2], (200, b'<!doctype html>{"version":"old"}'))
                    self.assertEqual(request("HEAD", "/")[:2], (200, b""))
                    status, old, headers = request("GET", "/semio-release.json")
                    self.assertEqual((status, old), (200, b'{"version":"old"}'))
                    self.assertEqual(request("POST", "/__draw_test_upgrade")[0], 204)
                    self.assertEqual(request("GET", "/")[:2], (200, b'<!doctype html>{"version":"new"}'))
                    status, body, _ = request("GET", "/semio-release.json", {
                        "If-Modified-Since": headers["Last-Modified"],
                    })
                    self.assertEqual((status, body), (200, b'{"version":"new"}'))
                    self.assertIn(b"Draw update test gate", request("GET", "/__draw_test_update_gate")[1])
                finally:
                    server.shutdown()
                    thread.join()


if __name__ == "__main__":
    unittest.main()
