import hashlib
import json
from pathlib import Path
import runpy
import tempfile
import unittest

root = Path(__file__).parent
replay = runpy.run_path(str(root / "xlsx-replay.py"))


class BrowserReceiptTest(unittest.TestCase):
    def test_exact_module_rejects_modified_bridge_with_unchanged_core(self):
        generated = root / "🗑️generated"
        generated.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=generated) as directory:
            module = Path(directory) / "module"
            module.mkdir()
            files = {"office.core.wasm": b"core", "🌉️bridge.js": b"bridge", "office.js": b"transpiled"}
            for name, content in files.items():
                (module / name).write_bytes(content)
            component = {"profile": "prototype", "sourceTreeDigest": "1" * 64, "provenanceSha256": "2" * 64}
            identity = {"owner": f"{replay["OFFICE"]}/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser", "plugin": "stdio-office", "package": "semio-hub-stdio-office-component", **component, "sourceCutDigest": "3" * 64}
            rows = [{"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()} for name, data in sorted(files.items(), key=lambda row: row[0].encode())]
            receipt = Path(directory) / "receipt.json"
            receipt.write_text(json.dumps({"version": 1, "identity": identity, "files": rows}, ensure_ascii=False) + "\n")
            verify = replay["require_browser_binding"]
            self.assertEqual(verify(module, receipt, component)["identity"], identity)
            encoded = receipt.read_bytes()
            receipt.unlink()
            with self.assertRaisesRegex(RuntimeError, "byte receipt is absent or invalid"):
                verify(module, receipt, component)
            receipt.write_bytes(encoded)
            (module / "unexpected.js").write_bytes(b"extra")
            with self.assertRaises(RuntimeError):
                verify(module, receipt, component)
            (module / "unexpected.js").unlink()
            incorrect = dict(component, provenanceSha256="4" * 64)
            with self.assertRaises(RuntimeError):
                verify(module, receipt, incorrect)
            (module / "🌉️bridge.js").write_bytes(b"tamper")
            self.assertEqual((module / "office.core.wasm").read_bytes(), b"core")
            with self.assertRaises(RuntimeError):
                verify(module, receipt, component)


if __name__ == "__main__":
    unittest.main()
